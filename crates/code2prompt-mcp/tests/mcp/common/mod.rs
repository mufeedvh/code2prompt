//! Shared helpers for the MCP integration tests.

use std::process::Stdio;

use rmcp::RoleClient;
use rmcp::service::RunningService;
use rmcp::transport::{ConfigureCommandExt, TokioChildProcess};
use rmcp::{ServiceExt, model::JsonObject};

/// Spawn the compiled `code2prompt-mcp` binary and complete the MCP handshake
/// (initialize + notifications/initialized) against it.
pub async fn start_client() -> anyhow::Result<RunningService<RoleClient, ()>> {
    let transport = TokioChildProcess::new(
        tokio::process::Command::new(env!("CARGO_BIN_EXE_code2prompt-mcp")).configure(|cmd| {
            cmd.stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
        }),
    )?;
    let client = ().serve(transport).await?;
    Ok(client)
}

/// A small codebase fixture: `main.rs`, `tests/test.rs` and `README.md`.
pub fn make_codebase() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("main.rs"), "fn main() { println!(\"hi\"); }\n").unwrap();
    std::fs::create_dir_all(dir.path().join("tests")).unwrap();
    std::fs::write(dir.path().join("tests/test.rs"), "#[test]\nfn t() {}\n").unwrap();
    std::fs::write(dir.path().join("README.md"), "# readme\n").unwrap();
    dir
}

/// Build a JSON object of tool arguments from any serializable value.
pub fn arguments(value: serde_json::Value) -> JsonObject {
    value
        .as_object()
        .cloned()
        .expect("tool arguments must be a JSON object")
}
