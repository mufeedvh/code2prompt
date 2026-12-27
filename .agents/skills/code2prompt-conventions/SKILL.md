---
name: code2prompt-conventions
description: Implement, refactor or review code2prompt features and tests across core, CLI/TUI, Python and the website.
metadata:
  internal: true
---

# Where behavior belongs

- `code2prompt-core` owns configuration types, selection, file processing, Git,
  analysis, tokenization and rendering. `Code2PromptSession` coordinates config,
  selection and loading. `SessionData` holds loaded codebase and Git results.
- `code2prompt` owns flags, config precedence, output destinations, clipboard
  and terminal UI. Keep state transitions in the model/session and rendering
  in views and widgets.
- `code2prompt-python` converts Python inputs, results and errors through PyO3.
  Delegate reusable behavior to core. The website demonstrates that behavior.

Trace changes through the consumers of the affected type or default. Preserve
serialized names, visible ordering, feature fallbacks and error context at I/O,
parsing and rendering boundaries. Use `Result` for recoverable failures.
Prefer existing dependencies. Check workspace dependencies before adding one.

Establish and preserve invariants at construction and mutation boundaries.
Prefer making invalid states unrepresentable through the type system.
Let internal methods rely on established invariants. Avoid redundant
defensive checks and fallback values that silently mask inconsistent states.

## Rust tests

- Keep private tests in a local `#[cfg(test)] mod tests`. Extend the relevant
  integration target in `tests/` for public behavior. No extra test wrapper there.
- Group by domain then behavior. Use inline modules for small suites and
  `tests/<domain>/main.rs` with submodules for larger ones. Name new cases by
  behavior without redundant `test_` prefixes or `_tests` module suffixes.
- Scope helpers to their domain. Use `rstest` when cases or fixtures remove
  duplication. Isolate filesystem, Git and user config in temporary directories.
- Before moving tests, capture `cargo test --locked -p <package> -- --list`.
  Compare afterwards, including feature-gated cases with `--all-features`.
  Check assertions and platform guards too, since counts alone can hide lost coverage.
