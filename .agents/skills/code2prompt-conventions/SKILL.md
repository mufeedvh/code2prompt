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

## TUI

- A bold red letter in a navigation or action label means pressing that letter
  activates it. Keep the remaining letters white, as in the Search field.
  Reuse `widgets::shortcut_label` for initial letters. Derive navigation keys
  from the displayed labels and keep shortcuts unique within each view.
- Preserve the red letter when styling the active tab. Hide shortcut emphasis
  while a text field captures those keys. Keep arrows and Vim keys available
  to the focused widget.
- Check keyboard behavior and rendered colors with and without optional views.
  For example, check Files, Imports and Calls when changing Selection navigation.
  Changes confined to noninteractive CLI output need no TUI shortcuts.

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
