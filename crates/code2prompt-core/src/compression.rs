//! Render source outlines with original line numbers and elision markers.

use crate::entity_map::EntitySummary;

/// Marker for a run of source lines left out of a compressed file. `…` cannot
/// start a statement in any supported language, so it is not mistaken for code.
const ELISION_MARKER: &str = "…";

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
pub(crate) fn is_compressible_extension(extension: &str) -> bool {
    !NON_CODE_EXTENSIONS
        .iter()
        .any(|ext| ext.eq_ignore_ascii_case(extension))
}

/// One output line of a compressed file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CompressedLine {
    /// 1-based source line this text came from; `None` for elision markers.
    line: Option<usize>,
    /// Rendered text, already indented by nesting depth.
    text: String,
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
/// `@property` / `def total(self):` and `#[derive(..)]` / `pub(crate) struct X` stay
/// together, and a multi-line `fn parse(` keeps its parameters and return type. Headers are indented by nesting, derived from line-range
/// containment, so a method sits under the class that holds it. Any run of
/// non-blank source lines not emitted (bodies, imports, top-level statements)
/// becomes one `…` marker, indented one level below the innermost entity that
/// contains the run's first line. Blank runs produce no marker.
///
/// Returns `None` when there are no entities, so the caller keeps the full file.
pub(crate) fn compress_to_signatures(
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
pub(crate) fn render_compressed(lines: &[CompressedLine], line_numbers: bool) -> String {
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
mod tests {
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
        assert!(contains_word("pub(crate) fn new(x: i32)", "new"));
        assert!(!contains_word("pub(crate) fn renew(x: i32)", "new"));
        assert!(!contains_word("pub(crate) fn news()", "new"));
    }

    #[test]
    fn rust_multiline_params_keep_return_type() {
        let src = "pub(crate) fn parse(\n    input: &str,\n    opts: Options,\n) -> Result<Ast> {\n    todo!()\n}\n";
        let got = compress_to_signatures(src, &[entity("parse", 1, 6)]).unwrap();
        assert_eq!(
            texts(&got),
            vec![
                "pub(crate) fn parse(",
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
