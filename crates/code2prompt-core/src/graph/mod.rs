//! Static analysis of selected sources with the `entity-map` feature.
//!
//! SEM resolves calls statically. Coverage varies by language and dynamic
//! targets can be missing. An absent edge does not prove code is unreachable.
//!
//! ```no_run
//! use code2prompt_core::{Code2PromptConfig, Code2PromptSession};
//!
//! # fn main() -> anyhow::Result<()> {
//! let config = Code2PromptConfig::builder().path("src").build()?;
//! let mut session = Code2PromptSession::new(config);
//! let analysis = session.analyze_graph()?;
//! let callers = analysis.calls().from("count_tokens")?.reverse().dfs().limit(50).subgraph()?;
//! println!("{}", callers.to_mermaid());
//! println!("{}", serde_json::to_string_pretty(&analysis.imports().graph())?);
//! # Ok(())
//! # }
//! ```

mod imports;
mod query;
mod result;

pub use query::{GraphError, GraphQuery};
pub use result::{GraphEdge, GraphNode, QueryStats, Subgraph};

use anyhow::{Context, Result, ensure};
use sem_core::parser::{
    graph::{EntityGraph, RefType},
    plugins::create_default_registry,
};
use serde::Serialize;
use std::{
    collections::HashMap,
    path::{Component, Path, PathBuf},
};

/// Relation and node granularity of a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GraphKind {
    Calls,
    Imports,
}

/// Immutable snapshot shared by all queries.
pub struct SemanticGraph {
    sem: EntityGraph,
    calls: Index,
    imports: Index,
}

impl SemanticGraph {
    /// Analyze selected UTF-8 paths relative to a project directory.
    /// Paths are normalized and deduplicated. SEM may skip unsupported or
    /// malformed files. Missing files and paths containing `..` are errors.
    /// Rust, Python and JS/TS files get an extra pass for file-level imports.
    /// Subsequent queries need no filesystem access.
    pub fn build(root: &Path, files: &[PathBuf]) -> Result<Self> {
        ensure!(
            root.is_dir(),
            "Invalid project directory {}",
            root.display()
        );
        let registry = create_default_registry();
        let mut paths = Vec::new();
        for file in files {
            let mut parts = Vec::new();
            for component in file.components() {
                match component {
                    Component::Normal(part) => {
                        parts.push(part.to_str().context("Non-UTF-8 source path")?)
                    }
                    Component::CurDir => (),
                    _ => anyhow::bail!("Expected a project-relative path: {}", file.display()),
                }
            }
            let path = parts.join("/");
            ensure!(
                root.join(&path).is_file(),
                "Invalid source file {}",
                file.display()
            );
            if registry.get_explicit_plugin(&path).is_some() {
                paths.push(path);
            }
        }
        paths.sort();
        paths.dedup();
        let (sem, entities) = EntityGraph::build(root, &paths, &registry);
        drop(entities);
        let mut calls = Index::new(
            sem.entities
                .values()
                .filter(|info| matches!(info.entity_type.as_str(), "function" | "method"))
                .map(|info| info.id.as_str().to_owned())
                .collect(),
        );
        let mut imports = Index::new(paths);
        for edge in &sem.edges {
            let from = edge.from_entity.as_str();
            let to = edge.to_entity.as_str();
            match edge.ref_type {
                RefType::Calls => calls.connect(from, to),
                RefType::Imports => {
                    let source = &sem.entities[from].file_path;
                    let target = &sem.entities[to].file_path;
                    if source != target && !imports::is_js_ts(source) {
                        imports.connect(source, target);
                    }
                }
                _ => (),
            }
        }
        imports::resolve(root, &mut imports)?;
        calls.finish();
        imports.finish();
        for (i, id) in calls.ids.iter().enumerate() {
            let name = &sem.entities[id.as_str()].name;
            calls.names.entry(name.clone()).or_default().push(i);
        }
        Ok(Self {
            sem,
            calls,
            imports,
        })
    }

    /// Functions and methods linked by SEM's direct call relations.
    /// Potential targets classified as dispatch are excluded, including ambiguous
    /// definitions behind different Rust `cfg` attributes.
    pub fn calls(&self) -> GraphView<'_> {
        GraphView {
            sem: &self.sem,
            index: &self.calls,
            kind: GraphKind::Calls,
        }
    }

    /// Selected files with a registered parser, linked by resolved internal imports.
    /// Includes Rust module declarations and relative JS/TS imports and re-exports.
    /// Bare JS/TS package specifiers are excluded. Other languages depend on SEM coverage.
    pub fn imports(&self) -> GraphView<'_> {
        GraphView {
            sem: &self.sem,
            index: &self.imports,
            kind: GraphKind::Imports,
        }
    }
}

struct Index {
    ids: Vec<String>,
    names: HashMap<String, Vec<usize>>,
    outgoing: Vec<Vec<usize>>,
    incoming: Vec<Vec<usize>>,
}

impl Index {
    fn new(mut ids: Vec<String>) -> Self {
        ids.sort();
        let n = ids.len();
        Self {
            ids,
            names: HashMap::new(),
            outgoing: vec![vec![]; n],
            incoming: vec![vec![]; n],
        }
    }

    fn lookup(&self, id: &str) -> Option<usize> {
        self.ids.binary_search_by(|key| key.as_str().cmp(id)).ok()
    }

    fn connect(&mut self, from: &str, to: &str) {
        if let (Some(a), Some(b)) = (self.lookup(from), self.lookup(to)) {
            self.outgoing[a].push(b);
        }
    }

    fn finish(&mut self) {
        for (a, targets) in self.outgoing.iter_mut().enumerate() {
            targets.sort_unstable();
            targets.dedup();
            for &b in targets.iter() {
                self.incoming[b].push(a);
            }
        }
    }
}

/// A reusable projection of the snapshot. Queries borrow the same indexes.
#[derive(Clone, Copy)]
pub struct GraphView<'a> {
    sem: &'a EntityGraph,
    index: &'a Index,
    kind: GraphKind,
}

impl<'a> GraphView<'a> {
    fn node(self, i: usize) -> GraphNode<'a> {
        let id = self.index.ids[i].as_str();
        match self.kind {
            GraphKind::Imports => GraphNode {
                id,
                path: id,
                name: id,
                parent: None,
                start_line: None,
                end_line: None,
            },
            GraphKind::Calls => {
                let info = &self.sem.entities[id];
                GraphNode {
                    id,
                    path: &info.file_path,
                    name: &info.name,
                    parent: info
                        .parent_id
                        .as_ref()
                        .and_then(|p| self.sem.entities.get(p))
                        .map(|p| p.name.as_str()),
                    start_line: Some(info.start_line),
                    end_line: Some(info.end_line),
                }
            }
        }
    }

    /// Materialize the complete view, including isolated nodes.
    pub fn graph(self) -> Subgraph<'a> {
        self.result((0..self.index.ids.len()).collect(), None, None, false)
    }
}
