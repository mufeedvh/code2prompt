//! Entity-level code map via [sem-core](https://github.com/Ataraxy-Labs/sem).
//!
//! When the `entity-map` feature is enabled, code2prompt extracts the structural
//! entities (functions, classes, methods, ...) from each source file using
//! sem-core's tree-sitter parsers. The result is exposed to templates both
//! per-file (`FileEntry.entities`) and as a top-level `code_map` aggregate, so a
//! prompt can include a compact outline of the codebase instead of, or alongside,
//! full file contents.
//!
//! sem-core is offline and emits no telemetry, so enabling this does not change
//! code2prompt's privacy posture.

use serde::{Deserialize, Serialize};

/// A single structural entity (function, class, method, ...) within a file.
///
/// This is a deliberately small projection of sem-core's internal entity type:
/// it carries only what a prompt template needs (name, kind, line range,
/// signature, parent), not source bodies or content hashes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EntitySummary {
    /// Entity name, e.g. `process_single_file`.
    pub name: String,
    /// Entity kind as reported by sem-core, e.g. `function`, `class`, `method`.
    pub kind: String,
    /// 1-based first line of the entity.
    pub start_line: usize,
    /// 1-based last line of the entity.
    pub end_line: usize,
    /// First line of the entity's source (its signature/declaration), trimmed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// Name of the enclosing entity (e.g. the class a method belongs to), if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
}

/// A file paired with its entity outline, used for the top-level `code_map`
/// template variable (an aggregate view alongside the per-file `entities`).
#[derive(Debug, Clone, Serialize)]
pub struct FileCodeMap {
    pub path: String,
    pub entities: Vec<EntitySummary>,
}

/// Extract the entity outline for one file's contents.
///
/// `file_path` is used by sem-core to pick the right language parser (by
/// extension). Returns an empty vector for files in languages sem-core does not
/// parse, so it is safe to call on every file.
#[cfg(feature = "entity-map")]
pub fn extract_entities(file_path: &str, content: &str) -> Vec<EntitySummary> {
    use sem_core::parser::plugins::create_default_registry;
    use sem_core::parser::registry::ParserRegistry;
    use std::cell::RefCell;
    use std::collections::HashMap;

    // One registry per worker thread: building it registers every language
    // plugin, so we amortize that across files rather than paying it per file,
    // while staying thread-safe inside code2prompt's rayon file pipeline.
    // NOTE: `ParserRegistry::new()` is empty; `create_default_registry()` is the
    // populated one the sem CLI uses.
    thread_local! {
        static REGISTRY: RefCell<ParserRegistry> = RefCell::new(create_default_registry());
    }

    REGISTRY.with(|cell| {
        let registry = cell.borrow();
        let entities = registry.extract_entities(file_path, content);

        // Resolve parent_id -> parent name so methods can show their class.
        let name_by_id: HashMap<&str, &str> = entities
            .iter()
            .map(|e| (e.id.as_str(), e.name.as_str()))
            .collect();

        entities
            .iter()
            .map(|e| {
                let signature = e
                    .content
                    .lines()
                    .next()
                    .map(|l| l.trim().to_string())
                    .filter(|s| !s.is_empty());
                let parent = e
                    .parent_id
                    .as_deref()
                    .and_then(|pid| name_by_id.get(pid).map(|n| n.to_string()));
                EntitySummary {
                    name: e.name.clone(),
                    kind: e.entity_type.clone(),
                    start_line: e.start_line,
                    end_line: e.end_line,
                    signature,
                    parent,
                }
            })
            .collect()
    })
}

/// No-op when the `entity-map` feature is disabled, so the rest of the codebase
/// compiles and runs identically without the sem-core dependency.
#[cfg(not(feature = "entity-map"))]
pub fn extract_entities(_file_path: &str, _content: &str) -> Vec<EntitySummary> {
    Vec::new()
}

/// Marker for a run of source lines left out of a compressed file. `…` cannot
/// start a statement in any supported language, so it is not mistaken for code.
pub const ELISION_MARKER: &str = "…";

/// Entity kind sem-core assigns to its fallback text chunks (unsupported languages).
const CHUNK_KIND: &str = "chunk";

/// Indentation per nesting level in a compressed file.
const COMPRESSED_INDENT: &str = "    ";

/// Extensions whose sem-core entities are document or data structure (headings,
/// keys, table rows), not code declarations. Such files keep their full contents
/// even when `compress` is on, because their outline would drop the content.
const NON_CODE_EXTENSIONS: &[&str] = &[
    "md", "mdx", "json", "toml", "yaml", "yml", "csv", "tsv", "tex", "latex", "cls", "sty",
];

/// Whether `compress` applies to files with this extension (case-insensitive,
/// no leading dot).
pub fn is_compressible_extension(extension: &str) -> bool {
    !NON_CODE_EXTENSIONS
        .iter()
        .any(|ext| ext.eq_ignore_ascii_case(extension))
}

/// One output line of a compressed file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompressedLine {
    /// 1-based source line this text came from; `None` for elision markers.
    pub line: Option<usize>,
    /// Rendered text, already indented by nesting depth.
    pub text: String,
}

struct Header {
    /// First source line of the entity (may be a decorator or attribute).
    start: usize,
    /// Last source line of the header: the line naming the entity, extended over
    /// any parameter list that is still open there.
    last: usize,
    /// Last source line of the entity.
    end: usize,
    depth: usize,
}

/// Reduces a file to the header lines of its entities, in source order.
///
/// A header runs from the entity's first line through the line that names it,
/// plus any following lines that close a parameter list opened there, so
/// `@property` / `def total(self):` and `#[derive(..)]` / `pub struct X` stay
/// together, and a multi-line `fn parse(` keeps its parameters and return type. Headers are indented by nesting, derived from line-range
/// containment, so a method sits under the class that holds it. Any run of
/// non-blank source lines not emitted (bodies, imports, top-level statements)
/// becomes one `…` marker, indented one level below the innermost entity that
/// contains the run's first line. Blank runs produce no marker.
///
/// Returns `None` when there are no entities, so the caller keeps the full file.
pub fn compress_to_signatures(
    content: &str,
    entities: &[EntitySummary],
) -> Option<Vec<CompressedLine>> {
    let lines: Vec<&str> = content.lines().collect();
    let total = lines.len();

    // sem-core emits `chunk` entities as a fallback for languages it has no
    // grammar for (blank-line-separated text blocks), so they are not declarations.
    let mut sorted: Vec<&EntitySummary> = entities
        .iter()
        .filter(|e| e.kind != CHUNK_KIND)
        .filter(|e| 1 <= e.start_line && e.start_line <= e.end_line && e.start_line <= total)
        .collect();
    // Outer entities first when they start on the same line, so nesting survives.
    sorted.sort_by(|a, b| {
        a.start_line
            .cmp(&b.start_line)
            .then(b.end_line.cmp(&a.end_line))
    });

    let mut headers: Vec<Header> = Vec::new();
    let mut open_ends: Vec<usize> = Vec::new();
    for e in sorted {
        // Starts inside the previous header: a duplicate or overlapping entity.
        if headers.last().is_some_and(|h| e.start_line <= h.last) {
            continue;
        }
        while open_ends.last().is_some_and(|&end| end < e.start_line) {
            open_ends.pop();
        }
        let last = header_last_line(&lines, e);
        headers.push(Header {
            start: e.start_line,
            last,
            end: e.end_line,
            depth: open_ends.len(),
        });
        open_ends.push(e.end_line);
    }
    if headers.is_empty() {
        return None;
    }

    let depth_at = |line: usize| -> Option<usize> {
        headers
            .iter()
            .filter(|h| h.start <= line && line <= h.end)
            .map(|h| h.depth)
            .max()
    };
    let push_gap = |out: &mut Vec<CompressedLine>, from: usize, to_exclusive: usize| {
        let first_code = (from..to_exclusive).find(|&l| !lines[l - 1].trim().is_empty());
        if let Some(first) = first_code {
            let depth = depth_at(first).map_or(0, |d| d + 1);
            out.push(CompressedLine {
                line: None,
                text: format!("{}{}", COMPRESSED_INDENT.repeat(depth), ELISION_MARKER),
            });
        }
    };

    let mut out = Vec::new();
    let mut last_emitted = 0usize;
    for h in &headers {
        push_gap(&mut out, last_emitted + 1, h.start);
        for line in h.start..=h.last {
            out.push(CompressedLine {
                line: Some(line),
                text: format!(
                    "{}{}",
                    COMPRESSED_INDENT.repeat(h.depth),
                    lines[line - 1].trim()
                ),
            });
        }
        last_emitted = h.last;
    }
    push_gap(&mut out, last_emitted + 1, total + 1);
    Some(out)
}

/// Most lines a header may run past its naming line. Bounds the damage when a
/// parameter list is unusually long or a count goes wrong.
const MAX_HEADER_EXTRA_LINES: usize = 24;

/// Most lines past the entity start searched for its naming line. Bounds the
/// scan so a long annotation block cannot pull in unrelated code.
const MAX_DECLARATION_SEARCH_LINES: usize = 64;

/// The last line of an entity's header. Finds the naming line: the first
/// non-annotation line, within `MAX_DECLARATION_SEARCH_LINES` of the entity
/// start and `end_line`, that names the entity as a whole word. Annotations
/// (`#[..]`, `@..`, `//`) are skipped, so `#[tokio::main]` does not end the
/// header on its own word `main`, and a line inside a multi-line attribute
/// (`#[pyo3(signature = (` then `path,`) is passed over when it does not name
/// the entity. The header still starts at the entity's first line, so
/// attributes stay with the declaration. From the naming line the header keeps
/// extending while `(` and `[` opened in the header are still unclosed, so a
/// multi-line parameter list and its return type stay together. It never runs
/// past `end_line` or `MAX_HEADER_EXTRA_LINES` lines past the naming line, and
/// it stops at a line that opens a body (see `opens_body`).
/// Falls back to the start line when no naming line is found, which never pulls
/// body lines into the header.
fn header_last_line(lines: &[&str], e: &EntitySummary) -> usize {
    let end = e.end_line.min(lines.len());
    let search_end = end.min(e.start_line + MAX_DECLARATION_SEARCH_LINES);
    let named = (e.start_line..=search_end)
        .find(|&l| !is_annotation(lines[l - 1]) && contains_word(lines[l - 1], &e.name));
    let Some(named) = named else {
        return e.start_line;
    };
    let mut open: i64 = (e.start_line..=named)
        .map(|l| bracket_balance(lines[l - 1]))
        .sum();
    let limit = end.min(named + MAX_HEADER_EXTRA_LINES);
    let mut last = named;
    while open > 0 && last < limit && !opens_body(lines[last - 1]) {
        last += 1;
        open += bracket_balance(lines[last - 1]);
    }
    last
}

/// Whether a header line ends by opening a body, `=> {` or `) {`. A `(` left
/// open by such a line belongs to a call whose callback is the body, as in
/// `it("works", () => {`, so the header must not run on through the body.
/// `({` and `, {` are not matched: those open an object pattern or literal
/// inside the parameter list.
fn opens_body(line: &str) -> bool {
    let t = line.trim_end();
    t.ends_with("=> {") || t.ends_with(") {")
}

/// Opened minus closed `(` and `[` on one line. Characters inside a
/// double-quoted string literal are skipped. Single quotes are not treated as
/// strings, because in Rust they are lifetimes (`<'a>`), and skipping from one
/// would hide the parentheses after it. Brackets `{}` and `<>` are not counted.
fn bracket_balance(line: &str) -> i64 {
    let mut balance = 0i64;
    let mut in_string = false;
    let mut escaped = false;
    for c in line.chars() {
        if in_string {
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '(' | '[' => balance += 1,
            ')' | ']' => balance -= 1,
            _ => {}
        }
    }
    balance
}

fn is_annotation(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with('#') || t.starts_with('@') || t.starts_with("//")
}

/// Whether `word` occurs in `line` delimited by non-identifier characters.
fn contains_word(line: &str, word: &str) -> bool {
    let is_ident = |c: char| c.is_alphanumeric() || c == '_';
    !word.is_empty()
        && line.match_indices(word).any(|(i, _)| {
            let before = line[..i].chars().next_back();
            let after = line[i + word.len()..].chars().next();
            !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
        })
}

/// Renders compressed lines as file content. With `line_numbers`, header lines
/// carry their original source line numbers, so `-l` output still points into the
/// real file; marker lines are unnumbered.
pub fn render_compressed(lines: &[CompressedLine], line_numbers: bool) -> String {
    lines
        .iter()
        .map(|l| match (line_numbers, l.line) {
            (true, Some(n)) => format!("{:4} | {}\n", n, l.text),
            (true, None) => format!("     | {}\n", l.text),
            (false, _) => format!("{}\n", l.text),
        })
        .collect()
}

#[cfg(test)]
mod compress_tests {
    use super::*;

    fn entity(name: &str, start: usize, end: usize) -> EntitySummary {
        EntitySummary {
            name: name.to_string(),
            kind: "function".to_string(),
            start_line: start,
            end_line: end,
            signature: None,
            parent: None,
        }
    }

    fn texts(lines: &[CompressedLine]) -> Vec<&str> {
        lines.iter().map(|l| l.text.as_str()).collect()
    }

    #[test]
    fn nested_methods_are_indented_under_their_class() {
        // 1 import / 2 class / 3 def add / 4 return / 5 blank / 6 def main / 7 pass
        let src = "import os\nclass Calc:\n    def add(self, a, b):\n        return a + b\n\ndef main():\n    pass\n";
        let ents = vec![
            entity("Calc", 2, 4),
            entity("add", 3, 4),
            entity("main", 6, 7),
        ];
        let got = compress_to_signatures(src, &ents).unwrap();
        assert_eq!(
            texts(&got),
            vec![
                "…",
                "class Calc:",
                "    def add(self, a, b):",
                "        …",
                "def main():",
                "    …",
            ]
        );
        let numbers: Vec<Option<usize>> = got.iter().map(|l| l.line).collect();
        assert_eq!(
            numbers,
            vec![None, Some(2), Some(3), None, Some(6), None],
            "header lines keep their original line numbers"
        );
    }

    #[test]
    fn decorator_stays_with_the_line_naming_the_entity() {
        let src = "class C:\n    @property\n    def total(self):\n        return 1\n";
        let ents = vec![entity("C", 1, 4), entity("total", 2, 4)];
        let got = compress_to_signatures(src, &ents).unwrap();
        assert_eq!(
            texts(&got),
            vec![
                "class C:",
                "    @property",
                "    def total(self):",
                "        …"
            ]
        );
    }

    #[test]
    fn blank_gaps_produce_no_marker() {
        let src = "fn a() {}\n\n\nfn b() {}\n";
        let ents = vec![entity("a", 1, 1), entity("b", 4, 4)];
        let got = compress_to_signatures(src, &ents).unwrap();
        assert_eq!(texts(&got), vec!["fn a() {}", "fn b() {}"]);
    }

    #[test]
    fn short_code_between_entities_is_marked() {
        let src = "fn a() {\n}\nfn b() {}\n";
        let ents = vec![entity("a", 1, 2), entity("b", 3, 3)];
        let got = compress_to_signatures(src, &ents).unwrap();
        assert_eq!(texts(&got), vec!["fn a() {", "    …", "fn b() {}"]);
    }

    #[test]
    fn fallback_chunks_are_not_declarations() {
        // sem-core's fallback for unknown languages: no declaration to keep.
        let src = "first block\nline two\n\nsecond block\n";
        let chunk = EntitySummary {
            kind: CHUNK_KIND.to_string(),
            ..entity("chunk", 1, 2)
        };
        assert_eq!(compress_to_signatures(src, &[chunk]), None);
    }

    #[test]
    fn no_entities_returns_none_so_caller_keeps_full_file() {
        assert_eq!(compress_to_signatures("{\"a\": 1}\n", &[]), None);
    }

    #[test]
    fn entities_outside_the_file_are_ignored() {
        let src = "fn a() {}\n";
        assert_eq!(compress_to_signatures(src, &[entity("ghost", 9, 12)]), None);
    }

    #[test]
    fn annotation_naming_the_entity_does_not_end_the_header() {
        let src = "#[tokio::main]\nasync fn main() {\n    run();\n}\n";
        let got = compress_to_signatures(src, &[entity("main", 1, 4)]).unwrap();
        assert_eq!(
            texts(&got),
            vec!["#[tokio::main]", "async fn main() {", "    …"]
        );
    }

    #[test]
    fn declaration_after_multiline_attribute_keeps_its_signature() {
        // pyo3's `#[pyo3(signature = (` spans lines; its inner `path,` does not
        // name the entity, so the declaration is the first later line that does.
        let src = "#[new]\n#[pyo3(signature = (\n    path,\n    *,\n    include_patterns=None,\n))]\n#[allow(clippy::too_many_arguments)]\nfn new(\n    path: PathBuf,\n    include_patterns: Option<Vec<String>>,\n) -> PyResult<Self> {\n    todo!()\n}\n";
        let got = compress_to_signatures(src, &[entity("new", 1, 13)]).unwrap();
        assert_eq!(
            texts(&got),
            vec![
                "#[new]",
                "#[pyo3(signature = (",
                "path,",
                "*,",
                "include_patterns=None,",
                "))]",
                "#[allow(clippy::too_many_arguments)]",
                "fn new(",
                "path: PathBuf,",
                "include_patterns: Option<Vec<String>>,",
                ") -> PyResult<Self> {",
                "    …",
            ]
        );
    }

    #[test]
    fn name_match_requires_whole_word() {
        assert!(contains_word("pub fn new(x: i32)", "new"));
        assert!(!contains_word("pub fn renew(x: i32)", "new"));
        assert!(!contains_word("pub fn news()", "new"));
    }

    #[test]
    fn rust_multiline_params_keep_return_type() {
        let src = "pub fn parse(\n    input: &str,\n    opts: Options,\n) -> Result<Ast> {\n    todo!()\n}\n";
        let got = compress_to_signatures(src, &[entity("parse", 1, 6)]).unwrap();
        assert_eq!(
            texts(&got),
            vec![
                "pub fn parse(",
                "input: &str,",
                "opts: Options,",
                ") -> Result<Ast> {",
                "    …",
            ]
        );
    }

    #[test]
    fn python_multiline_def_keeps_closing_colon() {
        let src = "def f(\n    a,\n    b,\n):\n    return a + b\n";
        let got = compress_to_signatures(src, &[entity("f", 1, 5)]).unwrap();
        assert_eq!(texts(&got), vec!["def f(", "a,", "b,", "):", "    …"]);
    }

    #[test]
    fn typescript_multiline_function_keeps_return_type() {
        let src = "function f(\n  a: string,\n  b: number\n): void {\n  return;\n}\n";
        let got = compress_to_signatures(src, &[entity("f", 1, 6)]).unwrap();
        assert_eq!(
            texts(&got),
            vec![
                "function f(",
                "a: string,",
                "b: number",
                "): void {",
                "    …"
            ]
        );
    }

    #[test]
    fn one_line_signature_is_unchanged() {
        let src = "fn a(x: i32) -> i32 {\n    x\n}\n";
        let got = compress_to_signatures(src, &[entity("a", 1, 3)]).unwrap();
        assert_eq!(texts(&got), vec!["fn a(x: i32) -> i32 {", "    …"]);
    }

    #[test]
    fn header_extension_is_capped_at_24_lines_past_the_naming_line() {
        // Naming line 1, 40 parameter lines, closing line 42, body 43.
        let mut src = String::from("fn big(\n");
        for i in 0..40 {
            src.push_str(&format!("    a{i}: u8,\n"));
        }
        src.push_str(") {\n}\n");
        let got = compress_to_signatures(&src, &[entity("big", 1, 43)]).unwrap();
        let header_lines: Vec<usize> = got.iter().filter_map(|l| l.line).collect();
        assert_eq!(header_lines, (1..=25).collect::<Vec<usize>>());
    }

    #[test]
    fn header_extension_never_passes_end_line() {
        // The parens stay open past the entity's end_line; the header must stop there.
        let src = "fn f(\n    a: u8,\n    b: u8,\n    c: u8,\n) {\n}\n";
        let got = compress_to_signatures(src, &[entity("f", 1, 3)]).unwrap();
        assert_eq!(texts(&got), vec!["fn f(", "a: u8,", "b: u8,", "…"]);
    }

    #[test]
    fn brackets_inside_string_literals_do_not_hold_header_open() {
        // The "(" in the default value is a string, so line 1 closes nothing and
        // line 3 `):` closes the real parameter list.
        let src = "def f(a=\"(\",\n    b=2,\n):\n    pass\n";
        let got = compress_to_signatures(src, &[entity("f", 1, 4)]).unwrap();
        assert_eq!(texts(&got), vec!["def f(a=\"(\",", "b=2,", "):", "    …"]);
    }

    #[test]
    fn callback_body_opened_inside_a_call_ends_the_header() {
        // `describe("suite", () => {` leaves its `(` open, but the `{` starts a
        // body. The header must stop there rather than run through the body.
        let src = "describe(\"suite\", () => {\n    it(\"works\", () => {\n        run();\n    });\n});\n";
        let ents = vec![entity("describe", 1, 5), entity("works", 2, 4)];
        let got = compress_to_signatures(src, &ents).unwrap();
        assert_eq!(
            texts(&got),
            vec![
                "describe(\"suite\", () => {",
                "    it(\"works\", () => {",
                "        …",
            ]
        );
    }

    #[test]
    fn destructured_parameter_still_keeps_its_closing_line() {
        // `({` opens an object pattern inside the parameter list, not a body.
        let src = "function f({\n  a,\n  b,\n}: Props): void {\n  return;\n}\n";
        let got = compress_to_signatures(src, &[entity("f", 1, 6)]).unwrap();
        assert_eq!(
            texts(&got),
            vec!["function f({", "a,", "b,", "}: Props): void {", "    …"]
        );
    }

    #[test]
    fn rust_lifetimes_do_not_open_a_string() {
        let src = "fn get<'a>(\n    x: &'a u8,\n) -> &'a u8 {\n    x\n}\n";
        let got = compress_to_signatures(src, &[entity("get", 1, 5)]).unwrap();
        assert_eq!(
            texts(&got),
            vec!["fn get<'a>(", "x: &'a u8,", ") -> &'a u8 {", "    …"]
        );
    }

    #[test]
    fn data_and_doc_formats_are_not_compressed() {
        assert!(!is_compressible_extension("md"));
        assert!(!is_compressible_extension("JSON"));
        assert!(is_compressible_extension("py"));
        assert!(is_compressible_extension("ts"));
    }

    #[test]
    fn render_numbers_headers_with_original_lines() {
        let lines = vec![
            CompressedLine {
                line: Some(7),
                text: "fn a() {".into(),
            },
            CompressedLine {
                line: None,
                text: "    …".into(),
            },
        ];
        assert_eq!(
            render_compressed(&lines, true),
            "   7 | fn a() {\n     |     …\n"
        );
        assert_eq!(render_compressed(&lines, false), "fn a() {\n    …\n");
    }
}

#[cfg(all(test, feature = "entity-map"))]
mod tests {
    use super::*;

    #[test]
    fn extracts_rust_entities() {
        let src = "pub struct Cache { size: usize }\n\nimpl Cache {\n    pub fn new(size: usize) -> Self { Cache { size } }\n}\n\nfn helper(x: i32) -> i32 { x * 2 }\n";
        let got = extract_entities("util.rs", src);
        assert!(!got.is_empty(), "expected entities, got none: {got:?}");
        assert!(got.iter().any(|e| e.name == "helper"));
    }

    #[test]
    fn extracts_python_entities() {
        let src = "class Calculator:\n    def add(self, a, b):\n        return a + b\n\ndef main():\n    pass\n";
        let got = extract_entities("math.py", src);
        assert!(!got.is_empty(), "expected entities, got none: {got:?}");
    }
}
