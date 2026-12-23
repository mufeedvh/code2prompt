//! Render declaration spans from the same syntax tree used for entity extraction.

use crate::entity_map::{EntitySummary, summarize};
use sem_core::model::entity::SemanticEntity;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::path::Path;
use tree_sitter::{Node, Tree};

const INDENT: &str = "    ";

// Document and data plugins describe sections or keys, not declarations.
pub(crate) fn is_compressible(path: &str) -> bool {
    let extension = Path::new(path)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    ![
        "md", "mdx", "json", "toml", "yaml", "yml", "csv", "tsv", "tex", "latex", "cls", "sty",
    ]
    .iter()
    .any(|ext| extension.eq_ignore_ascii_case(ext))
}

struct Header {
    start: usize,
    line: usize,
    header_end: usize,
    end: usize,
}

pub(crate) fn render(
    source: &str,
    entities: &[SemanticEntity],
    tree: Option<&Tree>,
    line_numbers: bool,
    include_map: bool,
) -> (Option<String>, Vec<EntitySummary>) {
    // A missing grammar or an unrecognized file must retain the original text.
    let mut signatures = HashMap::new();
    let code = tree.and_then(|tree| {
        let headers = collect_headers(
            source,
            entities,
            tree,
            include_map.then_some(&mut signatures),
        );
        (!headers.is_empty()).then(|| render_headers(source, headers, line_numbers))
    });
    let summaries = if include_map {
        summarize(entities, |e| {
            signatures.get(e.id.as_str()).map(|s| (*s).to_owned())
        })
    } else {
        Vec::new()
    };
    (code, summaries)
}

fn collect_headers<'a>(
    source: &'a str,
    entities: &'a [SemanticEntity],
    tree: &Tree,
    mut signatures: Option<&mut HashMap<&'a str, &'a str>>,
) -> Vec<Header> {
    let mut headers = Vec::new();
    let offsets: Vec<_> = std::iter::once(0)
        .chain(source.match_indices('\n').map(|(i, _)| i + 1))
        .collect();
    let mut positions = SourcePositions::default();
    for entity in entities {
        let Some((node, header)) =
            declaration(tree.root_node(), source, &offsets, entity, &mut positions)
        else {
            continue;
        };
        if let Some(signatures) = &mut signatures {
            signatures.insert(&entity.id, source[header.start..header.header_end].trim());
        }
        headers.push(header);

        // sem-core 0.13 omits required trait methods, but the Rust grammar exposes them.
        if node.kind() == "trait_item"
            && let Some(body) = node.child_by_field_name("body")
        {
            let mut cursor = body.walk();
            for method in body
                .named_children(&mut cursor)
                .filter(|n| n.kind() == "function_signature_item")
            {
                headers.extend(header_for_declaration(method, source));
            }
        }
    }
    headers
}

// sem-core provides exact text and lines, but no byte columns. A position
// can only be claimed once, even when identical declarations share a line.
#[derive(Default)]
struct SourcePositions {
    next: usize,
    used: HashSet<usize>,
}

fn declaration<'a>(
    root: Node<'a>,
    source: &str,
    offsets: &[usize],
    entity: &SemanticEntity,
    positions: &mut SourcePositions,
) -> Option<(Node<'a>, Header)> {
    let line = *offsets.get(entity.start_line.checked_sub(1)?)?;
    let end = offsets
        .get(entity.end_line)
        .copied()
        .unwrap_or(source.len());
    let text = entity.content.as_str();
    let first_char = text.chars().next()?.len_utf8();
    // Search forward in source order first. Retry earlier positions only
    // when the extractor returned entities out of order.
    let span = source.get(line..end)?;
    let from = positions.next.saturating_sub(line).min(span.len());
    let matches = |offset: usize| {
        span[offset..]
            .match_indices(text)
            .map(move |(i, _)| line + offset + i)
    };
    let forward = matches(from);
    let earlier = matches(0).take_while(|&i| i < line + from);
    forward.chain(earlier).find_map(|start| {
        let node = declaration_at(root, start, start + text.len())?;
        let header = header_for_declaration(node, source)?;
        if !positions.used.insert(start) {
            return None;
        }
        positions.next = start + first_char;
        Some((node, header))
    })
}

fn declaration_at(root: Node<'_>, start: usize, stop: usize) -> Option<Node<'_>> {
    let mut node = root.named_descendant_for_byte_range(start, stop)?;
    // Rust outer attributes are sibling nodes bundled into the entity content.
    if node.kind() == "source_file" || node.start_byte() != start || node.end_byte() != stop {
        node = node.first_named_child_for_byte(start)?;
        while node.kind() == "attribute_item" {
            node = node.next_named_sibling()?;
        }
    }
    if node.start_byte() < start || node.end_byte() != stop || node.is_error() {
        return None;
    }
    // sem-core includes the JS/TS export wrapper in the entity span. The inner
    // declaration owns the body, and header_for_declaration keeps the export prefix.
    if node.kind() == "export_statement" {
        return node.child_by_field_name("declaration");
    }
    Some(node)
}

fn header_for_declaration(node: Node<'_>, source: &str) -> Option<Header> {
    let mut first = node
        .parent()
        .filter(|p| p.kind() == "export_statement")
        .unwrap_or(node);
    while let Some(prev) = first
        .prev_named_sibling()
        .filter(|n| matches!(n.kind(), "attribute_item" | "decorator"))
    {
        first = prev;
    }

    let mut end = node.end_byte();
    let header_end = if let Some(body) = body_node(node) {
        let start = body.start_byte();
        // Keep the opening brace without including a same-line statement.
        start + usize::from(body.child(0).is_some_and(|child| child.kind() == "{"))
    } else {
        match node.kind() {
            "function_signature_item"
            | "method_signature"
            | "property_signature"
            | "function_signature"
            | "abstract_method_signature"
            | "type_item"
            | "type_alias_declaration"
            | "struct_item"
            | "mod_item"
            | "associated_type" => {
                if source[end..].starts_with(';') {
                    end += 1;
                }
                end
            }
            // Unknown declaration shapes may contain executable code. Only keep
            // the prefix through their name, or skip them if no name is available.
            _ => node.child_by_field_name("name")?.end_byte(),
        }
    };
    Some(Header {
        start: first.start_byte(),
        line: first.start_position().row + 1,
        header_end,
        end,
    })
}

fn body_node(node: Node<'_>) -> Option<Node<'_>> {
    let declaration = match node.kind() {
        // TypeScript stores the aliased type in the same field as a variable initializer.
        "type_alias_declaration" => return None,
        "decorated_definition" => node.child_by_field_name("definition")?,
        "lexical_declaration" | "variable_declaration" => node.named_child(0)?,
        "call_expression" => {
            let args = node.child_by_field_name("arguments")?;
            let mut cursor = args.walk();
            return args
                .named_children(&mut cursor)
                .find_map(|arg| arg.child_by_field_name("body"));
        }
        _ => node,
    };
    if let Some(body) = declaration.child_by_field_name("body") {
        return Some(body);
    }
    let value = declaration.child_by_field_name("value")?;
    Some(value.child_by_field_name("body").unwrap_or(value))
}

fn render_headers(source: &str, mut headers: Vec<Header>, numbered: bool) -> String {
    headers.sort_by_key(|h| (h.start, std::cmp::Reverse(h.end)));
    let mut output = String::new();
    let mut open = Vec::new();
    let mut last = 0;

    for h in headers {
        if h.start < last {
            continue;
        }
        render_gap(
            &mut output,
            &mut open,
            &source[last..h.start],
            last,
            numbered,
        );
        while open.last().is_some_and(|&end| end <= h.start) {
            open.pop();
        }
        for (i, text) in source[h.start..h.header_end].trim_end().lines().enumerate() {
            if numbered {
                write!(output, "{:4} | ", h.line + i).unwrap();
            }
            writeln!(output, "{}{}", INDENT.repeat(open.len()), text.trim()).unwrap();
        }
        open.push(h.end);
        last = h.header_end;
    }
    render_gap(&mut output, &mut open, &source[last..], last, numbered);
    output
}

// Consume each completed range once, including ranges that end inside a gap.
fn render_gap(
    output: &mut String,
    open: &mut Vec<usize>,
    skipped: &str,
    start: usize,
    numbered: bool,
) {
    let Some(offset) = skipped.find(|c: char| !c.is_whitespace()) else {
        return;
    };
    while open.last().is_some_and(|&end| end <= start + offset) {
        open.pop();
    }
    if numbered {
        output.push_str("     | ");
    }
    writeln!(output, "{}…", INDENT.repeat(open.len())).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_extensions_are_case_insensitive() {
        assert!(!is_compressible("example/README.MD"));
        assert!(!is_compressible("data.json"));
        assert!(is_compressible("main.rs"));
    }

    #[test]
    fn blank_gaps_do_not_emit_markers() {
        let mut output = String::new();
        render_gap(&mut output, &mut Vec::new(), "\n \n", 0, true);
        assert!(output.is_empty());
    }

    #[test]
    fn gap_depth_tracks_the_first_omitted_byte() {
        let mut output = String::new();
        let mut open = vec![100, 12];
        render_gap(&mut output, &mut open, "\n   omitted", 10, true);
        assert_eq!(output, "     |     …\n");
        assert_eq!(open, [100]);
    }

    #[test]
    fn matches_reordered_entities_to_their_source_positions() {
        let source = "fn first() { secret(); } fn second() { secret(); }";
        let (mut entities, tree) = crate::entity_map::parse("lib.rs", source);
        entities.reverse();
        let (code, map) = render(source, &entities, tree.as_ref(), false, true);
        assert_eq!(code.unwrap(), "fn first() {\n    …\nfn second() {\n    …\n");
        assert_eq!(map.len(), 2);
        for entity in map {
            assert_eq!(
                entity.signature.unwrap(),
                format!("fn {}() {{", entity.name)
            );
        }
    }
}
