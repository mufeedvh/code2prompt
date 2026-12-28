//! Tool argument types and their conversion into [`Code2PromptConfig`].
//!
//! Every field maps 1:1 onto an option of the code2prompt CLI so that an MCP
//! client can drive the same behavior programmatically. Optional fields left
//! unset fall back to the code2prompt defaults.

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use code2prompt_core::configuration::Code2PromptConfig;
use code2prompt_core::sort::FileSortMethod;
use code2prompt_core::template::OutputFormat;
use code2prompt_core::tokenizer::TokenizerType;
use rmcp::schemars;
use serde::Deserialize;

/// File/directory selection shared by every tool.
#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
pub struct SelectionArgs {
    #[schemars(description = "Path to the file or directory to analyze.")]
    pub path: String,
    #[schemars(
        description = "Glob patterns for files to include, e.g. [\"**/*.rs\", \"**/*.toml\"]. \
                       When omitted, every non-ignored file is included."
    )]
    pub include: Option<Vec<String>>,
    #[schemars(
        description = "Glob patterns for files to exclude, e.g. [\"tests/**\", \"**/*.md\"]."
    )]
    pub exclude: Option<Vec<String>>,
    #[schemars(description = "Include hidden files and directories. Default: false.")]
    pub hidden: Option<bool>,
    #[schemars(description = "Follow symbolic links during traversal. Default: false.")]
    pub follow_symlinks: Option<bool>,
    #[schemars(
        description = "Generate a full directory tree in the output, ignoring include/exclude rules. Default: false."
    )]
    pub full_directory_tree: Option<bool>,
}

/// Arguments of the `code2prompt` tool: selection plus output options.
#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
pub struct Code2PromptArgs {
    #[serde(flatten)]
    pub selection: SelectionArgs,
    #[schemars(description = "Output format of the generated prompt. Default: \"markdown\".")]
    pub output_format: Option<OutputFormatArg>,
    #[schemars(description = "Number the code lines in the output. Default: false.")]
    pub line_numbers: Option<bool>,
    #[schemars(description = "Use absolute paths in the output instead of relative ones. Default: false.")]
    pub absolute_path: Option<bool>,
    #[schemars(
        description = "Do not wrap code blocks in Markdown fences. Default: false."
    )]
    pub no_codeblock: Option<bool>,
    #[schemars(
        description = "Include the git diff (HEAD vs index) in the prompt. Default: false."
    )]
    pub diff: Option<bool>,
    #[schemars(description = "Sort order of files in the output. Default: \"name_asc\".")]
    pub sort: Option<SortArg>,
    #[schemars(description = "Tokenizer encoding used for the token count. Default: \"cl100k_base\".")]
    pub encoding: Option<EncodingArg>,
    #[schemars(
        description = "Custom Handlebars template used to render the prompt, overriding the default template."
    )]
    pub template: Option<String>,
}

/// Output format requested by the MCP client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OutputFormatArg {
    Markdown,
    Xml,
    Json,
}

/// File sort order requested by the MCP client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SortArg {
    NameAsc,
    NameDesc,
    DateAsc,
    DateDesc,
}

/// Tokenizer encoding requested by the MCP client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EncodingArg {
    O200kBase,
    Cl100kBase,
    P50kBase,
    P50kEdit,
    R50kBase,
}

impl From<OutputFormatArg> for OutputFormat {
    fn from(value: OutputFormatArg) -> Self {
        match value {
            OutputFormatArg::Markdown => OutputFormat::Markdown,
            OutputFormatArg::Xml => OutputFormat::Xml,
            OutputFormatArg::Json => OutputFormat::Json,
        }
    }
}

impl From<SortArg> for FileSortMethod {
    fn from(value: SortArg) -> Self {
        match value {
            SortArg::NameAsc => FileSortMethod::NameAsc,
            SortArg::NameDesc => FileSortMethod::NameDesc,
            SortArg::DateAsc => FileSortMethod::DateAsc,
            SortArg::DateDesc => FileSortMethod::DateDesc,
        }
    }
}

impl From<EncodingArg> for TokenizerType {
    fn from(value: EncodingArg) -> Self {
        match value {
            EncodingArg::O200kBase => TokenizerType::O200kBase,
            EncodingArg::Cl100kBase => TokenizerType::Cl100kBase,
            EncodingArg::P50kBase => TokenizerType::P50kBase,
            EncodingArg::P50kEdit => TokenizerType::P50kEdit,
            EncodingArg::R50kBase => TokenizerType::R50kBase,
        }
    }
}

impl SelectionArgs {
    /// Build a [`Code2PromptConfig`] from the selection arguments only.
    ///
    /// The path is canonicalized so that the rendered output always shows a
    /// stable absolute code path, and must point to an existing file or
    /// directory.
    pub fn build_config(&self) -> Result<Code2PromptConfig> {
        let raw_path = PathBuf::from(&self.path);
        if !raw_path.exists() {
            bail!(
                "path does not exist: {}",
                self.path
            );
        }
        let path = raw_path
            .canonicalize()
            .with_context(|| format!("cannot resolve path: {}", self.path))?;

        Code2PromptConfig::builder()
            .path(path)
            .include_patterns(self.include.clone().unwrap_or_default())
            .exclude_patterns(self.exclude.clone().unwrap_or_default())
            .hidden(self.hidden.unwrap_or(false))
            .follow_symlinks(self.follow_symlinks.unwrap_or(false))
            .full_directory_tree(self.full_directory_tree.unwrap_or(false))
            .build()
            .context("invalid code2prompt configuration")
    }
}

impl Code2PromptArgs {
    /// Build a full [`Code2PromptConfig`] from the tool arguments.
    pub fn build_config(&self) -> Result<Code2PromptConfig> {
        let mut builder = Code2PromptConfig::builder();
        let selection = self.selection.build_config()?;

        // Start from the selection config, then layer the output options.
        builder
            .path(selection.path)
            .include_patterns(selection.include_patterns)
            .exclude_patterns(selection.exclude_patterns)
            .hidden(selection.hidden)
            .follow_symlinks(selection.follow_symlinks)
            .full_directory_tree(selection.full_directory_tree)
            .line_numbers(self.line_numbers.unwrap_or(false))
            .absolute_path(self.absolute_path.unwrap_or(false))
            .no_codeblock(self.no_codeblock.unwrap_or(false))
            .diff_enabled(self.diff.unwrap_or(false))
            .output_format(
                self.output_format
                    .map(OutputFormat::from)
                    .unwrap_or_default(),
            )
            .sort_method(
                self.sort
                    .map(FileSortMethod::from)
                    .unwrap_or(FileSortMethod::NameAsc),
            )
            .encoding(
                self.encoding
                    .map(TokenizerType::from)
                    .unwrap_or_default(),
            );

        if let Some(template) = &self.template {
            builder
                .template_str(template.clone())
                .template_name("mcp_custom");
        }

        builder.build().context("invalid code2prompt configuration")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn selection(path: &std::path::Path) -> SelectionArgs {
        SelectionArgs {
            path: path.to_string_lossy().to_string(),
            include: None,
            exclude: None,
            hidden: None,
            follow_symlinks: None,
            full_directory_tree: None,
        }
    }

    fn args(path: &std::path::Path) -> Code2PromptArgs {
        Code2PromptArgs {
            selection: selection(path),
            output_format: None,
            line_numbers: None,
            absolute_path: None,
            no_codeblock: None,
            diff: None,
            sort: None,
            encoding: None,
            template: None,
        }
    }

    #[test]
    fn selection_builds_config_with_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let config = selection(dir.path()).build_config().unwrap();
        assert_eq!(config.path, dir.path().canonicalize().unwrap());
        assert!(config.include_patterns.is_empty());
        assert!(config.exclude_patterns.is_empty());
        assert!(!config.hidden);
        assert!(!config.follow_symlinks);
        assert!(!config.full_directory_tree);
        assert_eq!(config.output_format, OutputFormat::Markdown);
    }

    #[test]
    fn selection_maps_patterns_and_flags() {
        let dir = tempfile::tempdir().unwrap();
        let mut sel = selection(dir.path());
        sel.include = Some(vec!["**/*.rs".to_string()]);
        sel.exclude = Some(vec!["tests/**".to_string()]);
        sel.hidden = Some(true);
        sel.follow_symlinks = Some(true);
        sel.full_directory_tree = Some(true);

        let config = sel.build_config().unwrap();
        assert_eq!(config.include_patterns, vec!["**/*.rs".to_string()]);
        assert_eq!(config.exclude_patterns, vec!["tests/**".to_string()]);
        assert!(config.hidden);
        assert!(config.follow_symlinks);
        assert!(config.full_directory_tree);
    }

    #[test]
    fn selection_rejects_missing_path() {
        let mut sel = selection(std::path::Path::new("/definitely/not/a/real/path"));
        sel.path = "/definitely/not/a/real/path".to_string();
        let err = sel.build_config().unwrap_err();
        assert!(format!("{err:#}").contains("path does not exist"));
    }

    #[test]
    fn selection_accepts_single_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("main.rs");
        std::fs::write(&file, "fn main() {}").unwrap();
        let config = selection(&file).build_config().unwrap();
        assert_eq!(config.path, file.canonicalize().unwrap());
    }

    #[test]
    fn args_apply_output_options() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = args(dir.path());
        a.output_format = Some(OutputFormatArg::Json);
        a.line_numbers = Some(true);
        a.absolute_path = Some(true);
        a.no_codeblock = Some(true);
        a.diff = Some(true);
        a.sort = Some(SortArg::DateDesc);
        a.encoding = Some(EncodingArg::O200kBase);
        a.template = Some("{{#each files}}{{path}}{{/each}}".to_string());

        let config = a.build_config().unwrap();
        assert_eq!(config.output_format, OutputFormat::Json);
        assert!(config.line_numbers);
        assert!(config.absolute_path);
        assert!(config.no_codeblock);
        assert!(config.diff_enabled);
        assert_eq!(config.sort_method, Some(FileSortMethod::DateDesc));
        assert_eq!(config.encoding, TokenizerType::O200kBase);
        assert_eq!(
            config.template_str,
            "{{#each files}}{{path}}{{/each}}".to_string()
        );
        assert_eq!(config.template_name, "mcp_custom");
    }

    #[test]
    fn args_keep_core_defaults_when_options_are_unset() {
        let dir = tempfile::tempdir().unwrap();
        let config = args(dir.path()).build_config().unwrap();
        assert_eq!(config.output_format, OutputFormat::Markdown);
        assert!(!config.line_numbers);
        assert!(!config.diff_enabled);
        assert_eq!(config.sort_method, Some(FileSortMethod::NameAsc));
        assert_eq!(config.encoding, TokenizerType::Cl100kBase);
        assert!(config.template_str.is_empty());
    }

    #[test]
    fn args_reject_missing_path() {
        let mut a = args(std::path::Path::new("/definitely/not/a/real/path"));
        a.selection.path = "/definitely/not/a/real/path".to_string();
        let err = a.build_config().unwrap_err();
        assert!(format!("{err:#}").contains("path does not exist"));
    }

    #[test]
    fn enums_deserialize_from_snake_case() {
        let parsed: Code2PromptArgs = serde_json::from_value(serde_json::json!({
            "path": ".",
            "output_format": "xml",
            "sort": "date_asc",
            "encoding": "p50k_edit"
        }))
        .unwrap();
        assert_eq!(parsed.output_format, Some(OutputFormatArg::Xml));
        assert_eq!(parsed.sort, Some(SortArg::DateAsc));
        assert_eq!(parsed.encoding, Some(EncodingArg::P50kEdit));
    }

    #[test]
    fn invalid_enum_values_are_rejected() {
        let result: std::result::Result<Code2PromptArgs, _> =
            serde_json::from_value(serde_json::json!({ "path": ".", "output_format": "yaml" }));
        assert!(result.is_err());
        let result: std::result::Result<Code2PromptArgs, _> =
            serde_json::from_value(serde_json::json!({ "path": ".", "line_numbers": "yes" }));
        assert!(result.is_err());
    }
}
