//! CLI adapter for static graph queries.

use crate::args::SelectionArgs;
use anyhow::Result;
use clap::{Args, ValueEnum};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Kind {
    /// Functions and methods linked by direct calls
    Calls,
    /// Files linked by resolved internal imports
    Imports,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Format {
    Mermaid,
    Json,
}

#[derive(Debug, Args)]
pub struct GraphArgs {
    #[arg(value_enum)]
    kind: Kind,

    #[command(flatten)]
    selection: SelectionArgs,

    /// Start at a function (optionally path::Type::name) or a relative file path.
    /// Omit to export the entire graph.
    #[arg(long)]
    entry: Option<String>,

    /// Maximum hops from the entry (zero keeps only the entry)
    #[arg(long, requires = "entry")]
    depth: Option<usize>,

    /// Maximum nodes including the entry
    #[arg(long, requires = "entry")]
    limit: Option<std::num::NonZeroUsize>,

    /// Follow callers or importing files
    #[arg(long, requires = "entry", conflicts_with = "both")]
    reverse: bool,

    /// Follow both incoming and outgoing edges
    #[arg(long, requires = "entry")]
    both: bool,

    /// Visit branches depth-first instead of breadth-first
    #[arg(long, requires = "entry")]
    dfs: bool,

    /// Graph output format
    #[arg(long, value_enum, default_value = "mermaid")]
    format: Format,

    /// Write to a file (default or "-" for stdout)
    #[arg(short = 'o', visible_short_alias = 'O', long, value_name = "FILE")]
    output_file: Option<String>,

    /// Suppress configuration and progress messages
    #[arg(short, long)]
    quiet: bool,
}

#[cfg(not(feature = "entity-map"))]
pub fn run(_: GraphArgs) -> Result<()> {
    anyhow::bail!(
        "graph needs code2prompt built with the `entity-map` feature. Rebuild with --features entity-map"
    )
}

#[cfg(feature = "entity-map")]
pub fn run(args: GraphArgs) -> Result<()> {
    use crate::{config::selection_config, config_loader::load_config};
    use anyhow::Context;
    use code2prompt_core::{Code2PromptSession, template::write_to_file};
    use std::io::{self, Write};

    let base = load_config(args.quiet)?;
    let config = selection_config(Some(&base), &args.selection)?.build()?;
    let analysis = Code2PromptSession::new(config).analyze_graph()?;
    let view = match args.kind {
        Kind::Calls => analysis.calls(),
        Kind::Imports => analysis.imports(),
    };
    let result = if let Some(entry) = args.entry {
        let mut query = view.from(&entry)?;
        if args.reverse {
            query = query.reverse();
        } else if args.both {
            query = query.both();
        }
        if args.dfs {
            query = query.dfs();
        }
        if let Some(depth) = args.depth {
            query = query.depth(depth);
        }
        if let Some(limit) = args.limit {
            query = query.limit(limit.get());
        }
        query.subgraph()?
    } else {
        view.graph()
    };

    let output = match args.format {
        Format::Mermaid => result.to_mermaid(),
        Format::Json => serde_json::to_string_pretty(&result)? + "\n",
    };
    match args.output_file.as_deref() {
        None | Some("-") => io::stdout()
            .lock()
            .write_all(output.as_bytes())
            .context("Failed to write graph to stdout")?,
        Some(path) => write_to_file(path, &output)
            .with_context(|| format!("Failed to write graph to {path}"))?,
    }
    if !args.quiet {
        let suffix = if result.stats.truncated {
            " (truncated)"
        } else {
            ""
        };
        eprintln!(
            "Graph: nodes={}, edges={}{suffix}",
            result.node_count(),
            result.edge_count()
        );
    }
    Ok(())
}
