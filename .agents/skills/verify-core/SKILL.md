---
name: verify-core
description: "Process: Check code2prompt-core changes to selection, processing, Git, analysis, templates and session behavior."
metadata:
  kind: "process"
  internal: "true"
---

# Verify core

## Objective

Determine whether affected core selection, processing, Git, analysis,
rendering and session behavior matches the expected contract.

## Required competences

- `code2prompt-conventions`
- `contribution-principles`

## Procedure

Start with the affected integration target from `crates/code2prompt-core/tests/`,
for example `cargo test --locked -p code2prompt_core --test filter`. Append a
module filter such as `precedence::` to narrow it. Use `--lib` for private tests.

- For selection and loading, check which files are selected, listed in the
  tree and rendered. An excluded path can still appear in a full tree.
- For rendering, trace `build_template_data` through `render_prompt`. Check
  affected Markdown, XML, JSON and custom template output, including empty data.
- For optional features, exercise both extraction and the default fallback on
  the same fixture. Check actual output and ordering.

Run the shared Rust checks in `AGENTS.md` and verify affected adapters.

## Completion

Report the checks actually run and the behavior they established. State any relevant checks skipped and why. If a required environment or dependency is unavailable, stop that check and do not report it as passed.
