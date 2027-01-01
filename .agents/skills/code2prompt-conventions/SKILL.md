---
name: code2prompt-conventions
description: "Competence: Implement, refactor or review code2prompt features and tests across core, CLI/TUI, MCP, Python and the website."
metadata:
  kind: "competence"
  internal: "true"
---

# Code2prompt conventions

## Architecture

Keep reusable behavior in `code2prompt-core`. Adapters own
their interface-specific concerns.

- `code2prompt-core` owns configuration types, selection, file
  processing, Git, analysis, tokenization and rendering.
  `Code2PromptSession` coordinates configuration, selection
  and loading. `SessionData` holds loaded codebase and Git results.
- `code2prompt` owns CLI flags, configuration precedence, output
  destinations, clipboard and terminal UI.
- `code2prompt-mcp` owns tool schemas, protocol handling and response mapping.
- `code2prompt-python` converts Python inputs, results and errors
  through PyO3.
- `website` presents the product and documents its capabilities.

## Design principles

### Simplicity and abstraction

Keep code as simple as possible and as complex as necessary.
Apply KISS, DRY and YAGNI with judgment.

Introduce abstractions when they express a clear domain concept
or simplify the design. Do not require duplication before
introducing a well-founded abstraction. Avoid speculative
generality and unnecessary indirection.

### Rust

Write idiomatic Rust. Establish invariants at construction and
mutation boundaries. Prefer making invalid states unrepresentable
through the type system.

Let internal methods rely on established invariants. Avoid
redundant defensive checks and silent fallbacks. Use `Result`
for recoverable failures and preserve error context.

The workspace forbids unsafe Rust, including in tests. Every new crate
must inherit the workspace lints with `[lints]` and `workspace = true`.
Prefer safe standard library APIs or maintained abstractions for system calls.

If a requirement appears to need unsafe code, keep the lint in place.
Before proposing a policy change, explain the concrete requirement,
which safe alternatives failed and why, the smallest affected boundary,
the safety invariants and how they would be verified. Changing the policy
requires explicit maintainer approval.

### Dependencies

Favor technical independence. Reuse existing workspace dependencies
and the standard library where appropriate.

Justify new dependencies by the substantial complexity or
maintenance burden they eliminate. Assess maintenance activity,
transitive dependencies and long-term ownership costs.

Avoid reinventing mature, specialized solutions.

### Compatibility

Preserve existing public contracts by default. Propose breaking
changes when they materially improve the API or architecture.

Explain the current limitations, proposed design, tradeoffs,
affected consumers and migration path.

Breaking changes require explicit maintainer approval.

## TUI

- Keep state transitions in the model/session and rendering in views and widgets.
- A bold red letter in a navigation or action label means pressing that letter
  activates it. Keep the remaining letters white, as in the Search field.
  Reuse `widgets::shortcut_label` for initial letters. Derive navigation keys
  from the displayed labels and keep shortcuts unique within each view.
- Preserve the red letter when styling the active tab. Hide shortcut emphasis
  while a text field captures those keys. Keep arrows and Vim keys available
  to the focused widget.

## Rust tests

- Keep private tests in a local `#[cfg(test)] mod tests`. Extend the relevant
  integration target in `tests/` for public behavior. No extra test wrapper there.
- Group by domain then behavior. Use inline modules for small suites and
  `tests/<domain>/main.rs` with submodules for larger ones. Name new cases by
  behavior without redundant `test_` prefixes or `_tests` module suffixes.
- Scope helpers to their domain. Use `rstest` when cases or fixtures remove
  duplication. Isolate filesystem, Git and user config in temporary directories.
