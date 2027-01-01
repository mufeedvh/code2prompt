# Contributing to code2prompt

Keep shared logic in `code2prompt-core` and interface details in the CLI,
MCP or Python crate. The workspace forbids unsafe Rust, including in tests.

Keep each PR focused. For a bug fix, add a test that fails before the fix.
Describe the user-visible change and the checks you ran.

For Rust changes, run these from the repository root.

```sh
cargo test --locked
cargo test --locked --all-features
cargo clippy --locked --all-targets --all-features
```

For Python bindings, also run `uv run --locked pytest` in `crates/code2prompt-python`.
