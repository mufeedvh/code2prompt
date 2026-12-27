use super::Index;
use anyhow::{Context, Result};
use sem_core::parser::{
    ImportCandidates,
    calls::{
        self,
        ir::FileFacts,
        scope::{Def, ScopeTables},
    },
    js_ts_import_source_files_from_set,
    plugins::code::{language_config_for_content, parse_tree},
};
use std::{fs, path::Path};

// SEM drops file-level imports outside entity spans. Resolve them while the
// snapshot is built so later views never consult the working tree.
pub(super) fn resolve(root: &Path, index: &mut Index) -> Result<()> {
    let paths = &index.ids;
    let candidates = ImportCandidates::new(paths.iter().map(String::as_str));
    for (i, path) in paths.iter().enumerate() {
        if !is_js_ts(path) {
            continue;
        }
        let source = read(root, path)?;
        let Some(tree) = language_config_for_content(&source, path)
            .and_then(|config| parse_tree(config, &source))
        else {
            continue;
        };
        let root_node = tree.root_node();
        for statement in root_node.named_children(&mut root_node.walk()) {
            let Some(specifier) = statement.child_by_field_name("source") else {
                continue;
            };
            // Bare package specifiers fall back to matching an unrelated file by stem in SEM.
            let literal = &source[specifier.byte_range()];
            if !literal
                .get(1..)
                .is_some_and(|s| s.starts_with("./") || s.starts_with("../"))
            {
                continue;
            }
            let import = format!("import {literal}");
            for target in js_ts_import_source_files_from_set(path, &import, &candidates) {
                if let Some(j) = index.lookup(&target)
                    && i != j
                {
                    index.outgoing[i].push(j);
                }
            }
        }
    }
    for suffix in [".rs", ".py"] {
        let mut sources = Vec::new();
        for (i, path) in paths
            .iter()
            .enumerate()
            .filter(|(_, p)| p.ends_with(suffix))
        {
            if let Some(facts) = calls::lower_source(path, &read(root, path)?) {
                sources.push((i, facts));
            }
        }
        resolve_scopes(root, paths, &sources, &mut index.outgoing);
    }
    Ok(())
}

pub(super) fn is_js_ts(path: &str) -> bool {
    matches!(
        path.rsplit('.').next(),
        Some("js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "mts" | "cts")
    )
}

fn read(root: &Path, path: &str) -> Result<String> {
    let bytes = fs::read(root.join(path)).with_context(|| format!("Reading imports in {path}"))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn resolve_scopes(
    root: &Path,
    paths: &[String],
    sources: &[(usize, FileFacts)],
    edges: &mut [Vec<usize>],
) {
    let files: Vec<_> = sources
        .iter()
        .map(|(i, f)| (paths[*i].as_str(), f))
        .collect();
    let Some(lang) = files
        .first()
        .and_then(|(path, _)| calls::language_for(path))
    else {
        return;
    };
    let layout = lang.layout(root, &files);
    let facts: Vec<_> = files.iter().map(|(_, f)| *f).collect();
    let tables = ScopeTables::build(&facts, &layout);
    let scopes = tables.view();
    // SEM stores synthetic directory scopes after the scopes backed by files.
    let file_scopes: usize = facts.iter().map(|f| f.scopes.len()).sum();
    for (i, (source, file)) in sources.iter().enumerate() {
        if let Some((parent, _)) = layout.parent_of[i] {
            edges[sources[parent].0].push(*source);
        }
        for item in &file.uses {
            let scope = scopes.global(i as u32, item.scope);
            let (defs, consumed) = scopes.resolve_path(scope, &item.path.0);
            if consumed != item.path.0.len() {
                continue;
            }
            for def in defs {
                let file = match def {
                    Def::Fn(f, _) | Def::Type(f, _) | Def::Trait(f, _) | Def::Value(f, _) => f,
                    Def::Module(m) if (m as usize) < file_scopes => scopes.file_of(m),
                    _ => continue,
                };
                let target = sources[file as usize].0;
                if *source != target {
                    edges[*source].push(target);
                }
            }
        }
    }
}
