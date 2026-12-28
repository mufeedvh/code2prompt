//! # Code2Prompt MCP Server
//!
//! An MCP (Model Context Protocol) server, written in Rust on top of the
//! official [`rmcp`](https://crates.io/crates/rmcp) SDK, that exposes
//! [code2prompt](https://code2prompt.dev) as tools for LLM assistants.
//!
//! It speaks MCP over stdio and delegates all codebase processing to
//! `code2prompt-core`, so the generated prompts are identical to the CLI.
//!
//! ## Tools
//!
//! - `code2prompt` — render an LLM-ready prompt for a file or directory
//!   (with include/exclude globs, output format, template, sorting, ...).
//! - `list_files` — list the files a path would select, with the source tree
//!   and statistics, without rendering a full prompt.
//!
//! ## Running
//!
//! ```sh
//! cargo run -p code2prompt-mcp
//! ```
//!
//! Logs go to stderr; stdout is reserved for the MCP protocol.

pub mod args;
pub mod server;

pub use args::{Code2PromptArgs, EncodingArg, OutputFormatArg, SelectionArgs, SortArg};
pub use server::{Code2PromptMcpServer, FileListOutput, generate_prompt, list_selected_files};
