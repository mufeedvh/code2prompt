#![cfg(feature = "entity-map")]

mod analysis;
mod rendering;
mod traversal;

use code2prompt_core::graph::{SemanticGraph, Subgraph};
use std::{fs, path::PathBuf};
use tempfile::TempDir;

fn fixture(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in files {
        let file = dir.path().join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    dir
}

// Drop the source directory before making any query.
fn analyze(files: &[(&str, &str)]) -> SemanticGraph {
    let dir = fixture(files);
    let paths: Vec<_> = files.iter().map(|(name, _)| PathBuf::from(name)).collect();
    SemanticGraph::build(dir.path(), &paths).unwrap()
}

fn names<'a>(graph: &Subgraph<'a>) -> Vec<&'a str> {
    graph.nodes().iter().map(|n| n.name).collect()
}

fn edges<'a>(graph: &Subgraph<'a>) -> Vec<(&'a str, &'a str)> {
    let name = |id| graph.nodes().iter().find(|n| n.id == id).unwrap().name;
    let mut pairs: Vec<_> = graph
        .edges()
        .iter()
        .map(|e| (name(e.from), name(e.to)))
        .collect();
    pairs.sort();
    pairs
}
