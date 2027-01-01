---
name: verify-mcp
description: "Process: Check code2prompt-mcp protocol behavior, tool schemas, execution and structured responses."
metadata:
  kind: "process"
  internal: "true"
---

# Verify MCP

## Objective

Determine whether affected MCP protocol behavior, tool schemas, execution
and responses match the expected contract.

## Required competences

- `code2prompt-conventions`
- `contribution-principles`

## Procedure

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

## Completion

Report the checks actually run and the behavior they established. State any relevant checks skipped and why. If a required environment or dependency is unavailable, stop that check and do not report it as passed.
