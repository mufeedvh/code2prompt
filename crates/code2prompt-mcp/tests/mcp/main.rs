//! End-to-end MCP tests: spawn the real `code2prompt-mcp` binary and drive it
//! with an rmcp client over stdio, exercising the full protocol handshake.

mod common;
mod stdio;
mod tools;
