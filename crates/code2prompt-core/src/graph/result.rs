use super::{GraphKind, GraphView};
use serde::Serialize;
use std::{collections::HashMap, fmt::Write};

/// A selected file or function. IDs are opaque and reusable within this snapshot.
#[derive(Debug, Serialize)]
pub struct GraphNode<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub path: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_line: Option<usize>,
}

/// A directed relation between two node IDs.
#[derive(Debug, Serialize)]
pub struct GraphEdge<'a> {
    pub from: &'a str,
    pub to: &'a str,
}

/// Limits describe exploration of the snapshot, independent of parser coverage.
#[derive(Debug, Serialize)]
pub struct QueryStats {
    pub visited_nodes: usize,
    pub returned_nodes: usize,
    pub returned_edges: usize,
    /// Largest first-discovery depth. Absent for a complete view without an entry.
    pub max_depth_reached: Option<usize>,
    /// True if a depth or node limit left reachable nodes out of the result.
    pub truncated: bool,
}

/// Materialized view with all original edges between the selected nodes.
#[derive(Debug, Serialize)]
pub struct Subgraph<'a> {
    pub kind: GraphKind,
    pub entry: Option<&'a str>,
    nodes: Vec<GraphNode<'a>>,
    edges: Vec<GraphEdge<'a>>,
    pub stats: QueryStats,
}

impl<'a> GraphView<'a> {
    pub(super) fn result(
        self,
        order: Vec<usize>,
        start: Option<usize>,
        max_depth_reached: Option<usize>,
        truncated: bool,
    ) -> Subgraph<'a> {
        let mut nodes = Vec::with_capacity(order.len());
        let mut edges = Vec::new();
        let selected: std::collections::HashSet<_> = order.iter().copied().collect();
        for i in order {
            let node = self.node(i);
            for &j in &self.index.outgoing[i] {
                if selected.contains(&j) {
                    edges.push(GraphEdge {
                        from: node.id,
                        to: &self.index.ids[j],
                    });
                }
            }
            nodes.push(node);
        }
        Subgraph {
            kind: self.kind,
            entry: start.map(|i| self.index.ids[i].as_str()),
            stats: QueryStats {
                visited_nodes: nodes.len(),
                returned_nodes: nodes.len(),
                returned_edges: edges.len(),
                max_depth_reached,
                truncated,
            },
            nodes,
            edges,
        }
    }
}

impl<'a> Subgraph<'a> {
    /// Nodes in traversal order, or ID order for a complete view.
    pub fn nodes(&self) -> &[GraphNode<'a>] {
        &self.nodes
    }
    pub fn edges(&self) -> &[GraphEdge<'a>] {
        &self.edges
    }
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Render a standalone Mermaid flowchart without Markdown fences.
    pub fn to_mermaid(&self) -> String {
        let mut output = String::from("flowchart TD\n");
        let mut ids = HashMap::new();
        let mut counts = HashMap::new();
        for node in &self.nodes {
            *counts.entry(node.name).or_insert(0) += 1;
        }
        for (i, node) in self.nodes.iter().enumerate() {
            ids.insert(node.id, i);
            write!(output, "    n{i}[\"").unwrap();
            if counts[node.name] > 1
                && let Some(line) = node.start_line
            {
                escape(&mut output, node.path);
                write!(output, ":{line} ").unwrap();
            }
            if let Some(parent) = node.parent {
                escape(&mut output, parent);
                output.push_str("::");
            }
            escape(&mut output, node.name);
            output.push_str("\"]\n");
        }
        for edge in &self.edges {
            writeln!(output, "    n{} --> n{}", ids[edge.from], ids[edge.to]).unwrap();
        }
        output
    }
}

fn escape(output: &mut String, label: &str) {
    for c in label.chars() {
        match c {
            '"' | '#' | '&' | '<' | '>' | '`' | '\\' | '%' | ';' => {
                write!(output, "#{};", c as u32).unwrap()
            }
            c if c.is_control() => output.push(' '),
            c => output.push(c),
        }
    }
}
