//! MCP server exposing code2prompt as tools over the Model Context Protocol.
//!
//! The server is stateless: every tool call builds a fresh
//! [`Code2PromptSession`] from its arguments, so concurrent calls never share
//! mutable state. Blocking code2prompt work runs on the tokio blocking pool to
//! keep the async runtime responsive.

use anyhow::{Context, Result};
use code2prompt_core::session::{Code2PromptSession, RenderedPrompt};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig,
};
use rmcp::{ErrorData as McpError, ServerHandler, tool, tool_handler, tool_router};
use serde::Serialize;

use crate::args::{Code2PromptArgs, SelectionArgs};

/// The code2prompt MCP server.
///
/// Stateless: the tool router is rebuilt from `Self::tool_router()` by the
/// generated handler on each use.
#[derive(Debug, Clone, Default)]
pub struct Code2PromptMcpServer;

/// File inventory of a codebase, as returned by the `list_files` tool.
#[derive(Debug, Clone, Serialize)]
pub struct FileListOutput {
    pub absolute_code_path: String,
    pub source_tree: Option<String>,
    /// Relative paths of every file selected by the include/exclude rules.
    pub files: Vec<String>,
}

/// Generate a full prompt from the tool arguments (blocking).
pub fn generate_prompt(args: Code2PromptArgs) -> Result<RenderedPrompt> {
    let config = args.build_config()?;
    let mut session = Code2PromptSession::new(config);
    session.generate_prompt().context("failed to generate prompt")
}

/// Load a codebase and return its file inventory without rendering a prompt (blocking).
pub fn list_selected_files(args: SelectionArgs) -> Result<FileListOutput> {
    let config = args.build_config()?;
    let mut session = Code2PromptSession::new(config);
    session.load_codebase().context("failed to load codebase")?;
    let data = &session.data;
    Ok(FileListOutput {
        absolute_code_path: data.absolute_code_path.clone().unwrap_or_default(),
        source_tree: data.source_tree.clone(),
        files: data
            .files
            .as_ref()
            .map(|files| files.iter().map(|file| file.path.clone()).collect())
            .unwrap_or_default(),
    })
}

impl Code2PromptMcpServer {
    pub fn new() -> Self {
        Self
    }
}

#[tool_router]
impl Code2PromptMcpServer {
    #[tool(
        description = "Generate an LLM-ready prompt from a codebase. Returns the rendered prompt \
                       as text plus structured metadata (token count, file list, directory name). \
                       Use `list_files` first to inspect what a path would select."
    )]
    async fn code2prompt(
        &self,
        Parameters(args): Parameters<Code2PromptArgs>,
    ) -> Result<CallToolResult, McpError> {
        match tokio::task::spawn_blocking(move || generate_prompt(args)).await {
            Ok(Ok(rendered)) => {
                let structured = serde_json::json!({
                    "prompt": rendered.prompt,
                    "directory_name": rendered.directory_name,
                    "token_count": rendered.token_count,
                    "model_info": rendered.model_info,
                    "files": rendered.files,
                });
                let mut result =
                    CallToolResult::success(vec![ContentBlock::text(rendered.prompt.clone())]);
                result.structured_content = Some(structured);
                Ok(result)
            }
            Ok(Err(e)) => Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                "code2prompt failed: {e:#}"
            ))])),
            Err(e) => Err(McpError::internal_error(
                format!("code2prompt task failed: {e}"),
                None,
            )),
        }
    }

    #[tool(
        description = "List the files that code2prompt would include for a path, together with \
                       the source tree and statistics, without rendering a full prompt."
    )]
    async fn list_files(
        &self,
        Parameters(args): Parameters<SelectionArgs>,
    ) -> Result<CallToolResult, McpError> {
        match tokio::task::spawn_blocking(move || list_selected_files(args)).await {
            Ok(Ok(list)) => {
                let text = serde_json::to_string_pretty(&list)
                    .context("failed to serialize file list")
                    .map_err(|e| McpError::internal_error(format!("{e:#}"), None))?;
                let mut result = CallToolResult::success(vec![ContentBlock::text(text)]);
                result.structured_content = serde_json::to_value(&list).ok();
                Ok(result)
            }
            Ok(Err(e)) => Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                "list_files failed: {e:#}"
            ))])),
            Err(e) => Err(McpError::internal_error(
                format!("list_files task failed: {e}"),
                None,
            )),
        }
    }
}

#[tool_handler]
impl ServerHandler for Code2PromptMcpServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(
                "Code2Prompt MCP server. Use `list_files` to inspect which files a path \
                 selects, and `code2prompt` to render the full LLM-ready prompt for a \
                 codebase.",
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::{EncodingArg, OutputFormatArg, SortArg};

    fn make_codebase() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("main.rs"), "fn main() { println!(\"hi\"); }\n")
            .unwrap();
        std::fs::create_dir_all(dir.path().join("tests")).unwrap();
        std::fs::write(dir.path().join("tests/test.rs"), "#[test]\nfn t() {}\n").unwrap();
        std::fs::write(dir.path().join("README.md"), "# readme\n").unwrap();
        dir
    }

    fn selection_args(dir: &std::path::Path) -> SelectionArgs {
        SelectionArgs {
            path: dir.to_string_lossy().to_string(),
            include: None,
            exclude: None,
            hidden: None,
            follow_symlinks: None,
            full_directory_tree: None,
        }
    }

    fn prompt_args(dir: &std::path::Path) -> Code2PromptArgs {
        Code2PromptArgs {
            selection: selection_args(dir),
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

    mod generate_prompt {
        use super::*;

        #[test]
        fn renders_markdown_prompt_with_file_content() {
            let dir = make_codebase();
            let rendered = generate_prompt(prompt_args(dir.path())).unwrap();
            assert!(rendered.prompt.contains("fn main()"));
            assert!(rendered.prompt.contains("main.rs"));
            assert!(rendered.token_count > 0);
            assert_eq!(rendered.files.len(), 3);
            assert!(!rendered.directory_name.is_empty());
            assert!(!rendered.model_info.is_empty());
        }

        #[test]
        fn include_and_exclude_filter_files() {
            let dir = make_codebase();
            let mut args = prompt_args(dir.path());
            args.selection.include = Some(vec!["**/*.rs".to_string()]);
            args.selection.exclude = Some(vec!["tests/**".to_string()]);
            let rendered = generate_prompt(args).unwrap();
            assert_eq!(rendered.files, vec!["main.rs".to_string()]);
            assert!(rendered.prompt.contains("fn main()"));
            assert!(!rendered.prompt.contains("#[test]"));
        }

        #[test]
        fn json_output_format_produces_parseable_envelope() {
            let dir = make_codebase();
            let mut args = prompt_args(dir.path());
            args.output_format = Some(OutputFormatArg::Json);
            let rendered = generate_prompt(args).unwrap();
            let value: serde_json::Value = serde_json::from_str(&rendered.prompt).unwrap();
            assert!(value["prompt"].as_str().unwrap().contains("fn main()"));
            assert!(value["token_count"].as_u64().unwrap() > 0);
            assert_eq!(value["files"].as_array().unwrap().len(), 3);
        }

        #[test]
        fn custom_template_is_used() {
            let dir = make_codebase();
            let mut args = prompt_args(dir.path());
            args.template = Some("FILES:{{#each files}} {{path}}{{/each}}".to_string());
            let rendered = generate_prompt(args).unwrap();
            assert!(rendered.prompt.starts_with("FILES:"));
            assert!(rendered.prompt.contains("main.rs"));
            assert!(rendered.prompt.contains("README.md"));
        }

        #[test]
        fn line_numbers_and_sort_are_forwarded() {
            let dir = make_codebase();
            let mut args = prompt_args(dir.path());
            args.line_numbers = Some(true);
            args.sort = Some(SortArg::NameDesc);
            args.encoding = Some(EncodingArg::O200kBase);
            let rendered = generate_prompt(args).unwrap();
            assert!(rendered.prompt.contains("1 |"));
            let pos_readme = rendered.prompt.find("README.md");
            let pos_main = rendered.prompt.find("main.rs");
            assert!(
                pos_main < pos_readme,
                "name_desc should list main.rs before README.md"
            );
        }

        #[test]
        fn missing_path_is_an_error() {
            let mut args = prompt_args(std::path::Path::new("/no/such/path"));
            args.selection.path = "/no/such/path".to_string();
            let err = generate_prompt(args).unwrap_err();
            assert!(format!("{err:#}").contains("path does not exist"));
        }
    }

    mod list_selected_files {
        use super::*;

        #[test]
        fn lists_all_files_with_tree_and_stats() {
            let dir = make_codebase();
            let list = list_selected_files(selection_args(dir.path())).unwrap();
            assert_eq!(list.files.len(), 3);
            assert!(list.files.contains(&"main.rs".to_string()));
            assert!(list.source_tree.is_some());
            assert!(!list.absolute_code_path.is_empty());
        }

        #[test]
        fn respects_include_patterns() {
            let dir = make_codebase();
            let mut sel = selection_args(dir.path());
            sel.include = Some(vec!["**/*.md".to_string()]);
            let list = list_selected_files(sel).unwrap();
            assert_eq!(list.files, vec!["README.md".to_string()]);
        }

        #[test]
        fn missing_path_is_an_error() {
            let mut sel = selection_args(std::path::Path::new("/no/such/path"));
            sel.path = "/no/such/path".to_string();
            let err = list_selected_files(sel).unwrap_err();
            assert!(format!("{err:#}").contains("path does not exist"));
        }
    }

    mod tool_handlers {
        use super::*;

        #[tokio::test]
        async fn code2prompt_tool_returns_success_with_structured_content() {
            let dir = make_codebase();
            let server = Code2PromptMcpServer::new();
            let result = server
                .code2prompt(Parameters(prompt_args(dir.path())))
                .await
                .unwrap();
            assert_ne!(result.is_error, Some(true));
            let text = result.content[0].as_text().unwrap().text.clone();
            assert!(text.contains("fn main()"));
            let structured = result.structured_content.unwrap();
            assert!(structured["token_count"].as_u64().unwrap() > 0);
            assert_eq!(structured["files"].as_array().unwrap().len(), 3);
        }

        #[tokio::test]
        async fn code2prompt_tool_reports_errors_as_tool_error_not_protocol_error() {
            let dir = make_codebase();
            let mut args = prompt_args(dir.path());
            args.selection.path = "/no/such/path".to_string();
            let server = Code2PromptMcpServer::new();
            let result = server.code2prompt(Parameters(args)).await.unwrap();
            assert_eq!(result.is_error, Some(true));
            let text = result.content[0].as_text().unwrap().text.clone();
            assert!(text.contains("path does not exist"));
        }

        #[tokio::test]
        async fn list_files_tool_returns_file_list() {
            let dir = make_codebase();
            let server = Code2PromptMcpServer::new();
            let result = server
                .list_files(Parameters(selection_args(dir.path())))
                .await
                .unwrap();
            let structured = result.structured_content.unwrap();
            assert_eq!(structured["files"].as_array().unwrap().len(), 3);
            assert!(structured["source_tree"].is_string());
        }

        #[tokio::test]
        async fn list_files_tool_reports_missing_path() {
            let mut sel = selection_args(std::path::Path::new("/no/such/path"));
            sel.path = "/no/such/path".to_string();
            let server = Code2PromptMcpServer::new();
            let result = server.list_files(Parameters(sel)).await.unwrap();
            assert_eq!(result.is_error, Some(true));
        }

        #[tokio::test]
        async fn server_info_advertises_tools() {
            let server = Code2PromptMcpServer::new();
            let info = ServerHandler::get_info(&server);
            assert!(info.capabilities.tools.is_some());
            assert!(info.instructions.is_some());
        }
    }
}
