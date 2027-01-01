//! Command-line argument parsing and validation.
//!
//! This module defines the CLI structure using clap for parsing command-line arguments
//! and options for the code2prompt tool. It supports both TUI and CLI modes with
//! comprehensive configuration options for file selection, output formatting,
//! tokenization, and git integration.
use anyhow::{Result, anyhow};
use clap::{
    Parser,
    builder::{PossibleValue, PossibleValuesParser, TypedValueParser},
};
use code2prompt_core::{
    sort::FileSortMethod, template::OutputFormat, tokenizer::TokenFormat, tokenizer::TokenizerType,
};
use serde::de::DeserializeOwned;
use std::path::PathBuf;

// ~~~ CLI Arguments ~~~
#[derive(Parser, Debug)]
#[clap(
    name = env!("CARGO_PKG_NAME"),
    version = env!("CARGO_PKG_VERSION"),
    author = env!("CARGO_PKG_AUTHORS")
)]
#[command(arg_required_else_help = true, args_conflicts_with_subcommands = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    #[command(flatten)]
    pub selection: SelectionArgs,

    /// Optional output file (use "-" for stdout)
    #[arg(short = 'O', long = "output-file", value_name = "FILE")]
    pub output_file: Option<String>,

    /// Launch the Terminal User Interface
    #[clap(long)]
    pub tui: bool,

    /// Output format
    #[clap(
        short = 'F',
        long = "output-format",
        value_parser = serde_values_parser::<OutputFormat, _>(["markdown", "json", "xml"])
    )]
    pub output_format: Option<OutputFormat>,

    /// Optional Path to a custom Handlebars template
    #[clap(short, long, value_name = "TEMPLATE")]
    pub template: Option<PathBuf>,

    /// List the full directory tree
    #[clap(long)]
    pub full_directory_tree: bool,

    /// Token encoding to use for token count
    #[clap(
        long,
        value_parser = serde_values_parser::<TokenizerType, _>([
            PossibleValue::new("o200k").alias("O200kBase"),
            PossibleValue::new("cl100k").alias("Cl100kBase"),
            PossibleValue::new("p50k").alias("P50kBase"),
            PossibleValue::new("p50k_edit").alias("P50kEdit"),
            PossibleValue::new("r50k").alias("R50kBase"),
        ]),
    )]
    pub encoding: Option<TokenizerType>,

    /// Display the estimated token count of the generated prompt. Accepts a format: "raw" (machine parsable) or "format" (human readable)
    #[clap(
        long,
        value_parser = serde_values_parser::<TokenFormat, _>(["raw", "format"]),
    )]
    pub token_format: Option<TokenFormat>,

    /// Include git diff
    #[clap(short, long)]
    pub diff: bool,

    /// Retrieve git log between two branches, e.g. `main feature` or `main..feature`
    #[clap(long, value_name = "BRANCHES", num_args = 1..=2)]
    pub git_log_branch: Option<Vec<String>>,

    /// Add line numbers to the source code
    #[clap(short, long)]
    pub line_numbers: bool,

    /// If true, paths in the output will be absolute instead of relative.
    #[clap(long)]
    pub absolute_paths: bool,

    /// Disable wrapping code inside markdown code blocks
    #[clap(long)]
    pub no_codeblock: bool,

    /// Include an entity-level code map (functions, classes, methods with line
    /// ranges and signatures) for each file, via sem-core. Requires building
    /// code2prompt with the `entity-map` feature.
    #[clap(long)]
    pub entity_map: bool,

    /// Replace supported source bodies with signatures and mark omissions with `…`.
    /// Files without usable declarations keep their contents. Requires the
    /// `entity-map` build feature. Add --entity-map to also request a code map.
    #[clap(long)]
    pub compress: bool,

    /// Copy output to clipboard
    #[clap(short = 'c', long)]
    pub clipboard: bool,

    /// Optional Disable copying to clipboard (deprecated, use default behavior)
    #[clap(long, hide = true)]
    pub no_clipboard: bool,

    /// Sort order for files
    #[clap(
        long,
        value_parser = serde_values_parser::<FileSortMethod, _>([
            "name_asc", "name_desc", "date_asc", "date_desc",
        ]),
    )]
    pub sort: Option<FileSortMethod>,

    /// Suppress progress and success messages
    #[clap(short = 'q', long)]
    pub quiet: bool,

    /// Display a visual token map of files (similar to disk usage tools)
    #[clap(long)]
    pub token_map: bool,

    /// Maximum number of lines to display in token map (default: terminal height - 10)
    #[clap(long, value_name = "NUMBER")]
    pub token_map_lines: Option<usize>,

    /// Minimum percentage of tokens to display in token map (default: 0.1%)
    #[clap(long, value_name = "PERCENT")]
    pub token_map_min_percent: Option<f64>,

    /// Maximum file size in bytes to read and tokenize (0 disables the limit, default: 10485760)
    #[clap(long, value_name = "BYTES")]
    pub max_file_size: Option<u64>,


    #[arg(long, hide = true)]
    pub clipboard_daemon: bool,
}

/// Parses a serde enum from one of `values`, so clap lists exactly those
/// values in help and in invalid-value errors instead of the enum's
/// internal variant names. Hidden aliases stay accepted but unlisted.
fn serde_values_parser<T, I>(values: I) -> impl TypedValueParser<Value = T>
where
    T: DeserializeOwned + Clone + Send + Sync + 'static,
    I: IntoIterator,
    I::Item: Into<PossibleValue>,
{
    PossibleValuesParser::new(values).try_map(|s| {
        serde_json::from_value::<T>(serde_json::Value::String(s))
            .map_err(|e| anyhow!("Failed to parse value: {}", e))
    })
}

/// Reads the branches of `flag`, given as `main feature` or as the range `main..feature`.
pub fn parse_branches(
    flag: &str,
    values: &Option<Vec<String>>,
) -> Result<Option<(String, String)>> {
    let Some(values) = values else {
        return Ok(None);
    };
    let branches = match values.as_slice() {
        [range] => range.split_once(".."),
        [from, to] => Some((from.as_str(), to.as_str())),
        _ => None,
    };
    // Git allows neither `..` in a branch name nor a dot at its start.
    branches
        .filter(|(from, to)| {
            [from, to]
                .iter()
                .all(|name| !name.is_empty() && !name.starts_with('.') && !name.contains(".."))
        })
        .map(|(from, to)| Some((from.to_string(), to.to_string())))
        .ok_or_else(|| {
            anyhow!(
                "expected two branch names, e.g. `{flag} main feature` or `{flag} main..feature` \
                 (a path goes before the option)"
            )
        })
}

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Explore static calls or imports (requires the entity-map build feature)
    Graph(crate::graph::GraphArgs),
}

#[derive(Debug, clap::Args)]
pub struct SelectionArgs {
    /// Path to the codebase directory (defaults to the configured `path`, then ".")
    #[arg(value_name = "PATH_TO_ANALYZE")]
    pub path: Option<PathBuf>,

    /// Patterns to include
    #[clap(short = 'i', long = "include")]
    pub include: Vec<String>,

    /// Patterns to exclude
    #[clap(short = 'e', long = "exclude")]
    pub exclude: Vec<String>,

    /// Generate git diff between two branches, e.g. `main feature` or `main..feature`
    #[clap(long, value_name = "BRANCHES", num_args = 1..=2)]
    pub git_diff_branch: Option<Vec<String>>,

    /// Follow symlinks
    #[clap(short = 'L', long)]
    pub follow_symlinks: bool,

    /// Include hidden directories and files
    #[clap(long)]
    pub hidden: bool,

    /// Skip Git ignore rules from .gitignore, .git/info/exclude, and global Git excludes
    #[clap(long)]
    pub no_ignore: bool,

    /// Start with all files deselected
    #[clap(long)]
    pub deselected: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invalid_value_error(flag: &str) -> String {
        Cli::try_parse_from(["code2prompt", ".", flag, "bogus"])
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn invalid_encoding_lists_usable_values() {
        let error = invalid_value_error("--encoding");
        assert!(
            error.contains("[possible values: o200k, cl100k, p50k, p50k_edit, r50k]"),
            "{error}"
        );
        for internal in [
            "O200kBase",
            "Cl100kBase",
            "P50kBase",
            "P50kEdit",
            "R50kBase",
        ] {
            assert!(!error.contains(internal), "{error}");
        }
    }

    #[test]
    fn invalid_enum_flags_list_usable_values() {
        for (flag, values) in [
            ("--output-format", "[possible values: markdown, json, xml]"),
            (
                "--sort",
                "[possible values: name_asc, name_desc, date_asc, date_desc]",
            ),
            ("--token-format", "[possible values: raw, format]"),
        ] {
            let error = invalid_value_error(flag);
            assert!(error.contains(values), "{flag}: {error}");
        }
    }

    #[test]
    fn documented_values_parse() {
        for (flag, values) in [
            (
                "--encoding",
                &["o200k", "cl100k", "p50k", "p50k_edit", "r50k"][..],
            ),
            ("--output-format", &["markdown", "json", "xml"][..]),
            (
                "--sort",
                &["name_asc", "name_desc", "date_asc", "date_desc"][..],
            ),
            ("--token-format", &["raw", "format"][..]),
        ] {
            for value in values {
                Cli::try_parse_from(["code2prompt", ".", flag, value])
                    .unwrap_or_else(|error| panic!("{flag} {value}: {error}"));
            }
        }
    }

    #[test]
    fn internal_encoding_names_still_parse() {
        for (name, expected) in [
            ("O200kBase", TokenizerType::O200kBase),
            ("Cl100kBase", TokenizerType::Cl100kBase),
            ("P50kBase", TokenizerType::P50kBase),
            ("P50kEdit", TokenizerType::P50kEdit),
            ("R50kBase", TokenizerType::R50kBase),
        ] {
            let cli = Cli::try_parse_from(["code2prompt", ".", "--encoding", name]).unwrap();
            assert_eq!(cli.encoding, Some(expected), "{name}");
        }
    }
}
