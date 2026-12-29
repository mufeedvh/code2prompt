---
name: verify-mcp
description: Check code2prompt-mcp protocol behavior, tool schemas, execution and structured responses.
metadata:
  internal: true
---

# Verify MCP

Run `cargo test --locked -p code2prompt-mcp --test mcp`.
Use the existing rmcp client and fixtures in `tests/mcp/common/`.

- For protocol and discovery changes, extend `stdio.rs`.
  Check advertised capabilities, tool names, descriptions,
  required arguments and enum values.
- For tool behavior, extend `tools.rs`. Verify both textual
  and structured content against known input.
- Distinguish protocol errors from tool execution errors.
  Check the error representation exposed to clients.
- Keep stdout exclusively for MCP traffic and logs on stderr.
- For shared selection or rendering changes, verify consistency
  with core behavior and affected tools.

Finish with the shared Rust checks in `AGENTS.md`.
