//! Binary entry point: serve the code2prompt MCP server over stdio.

use anyhow::Result;
use code2prompt_mcp::Code2PromptMcpServer;
use rmcp::{ServiceExt, transport::stdio};

#[tokio::main]
async fn main() -> Result<()> {
    // stdout carries the MCP protocol; logs must go to stderr only.
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(filter)
        .init();

    tracing::info!("starting code2prompt-mcp server on stdio");
    let server = Code2PromptMcpServer::new().serve(stdio()).await?;
    server.waiting().await?;
    Ok(())
}
