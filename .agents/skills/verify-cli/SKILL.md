---
name: verify-cli
description: "Process: Check code2prompt flags, configuration precedence, output routing and TUI behavior."
metadata:
  kind: "process"
  internal: "true"
---

# Verify CLI and TUI

## Objective

Determine whether affected CLI and TUI behavior matches the expected
contract for flags, configuration, output and interaction.

## Required competences

- `code2prompt-conventions`
- `contribution-principles`

## Procedure

Extend the relevant target in `crates/code2prompt/tests/` using `tests/common/`.
Run `cargo test --locked -p code2prompt --test <target>` from the root.

- Check flag names and defaults with `cargo run --locked --quiet -- --help`.
  Test behavior through the binary. Set its working directory as well as its
  input path to a temporary fixture. Isolate user config too.
- For config changes, cover omitted and explicit arguments. In `build_session`,
  either CLI pattern list replaces **both** configured lists. TUI currently
  passes no config source.
- Assert prompt data on stdout, human diagnostics on stderr and file output
  at the requested destination.
  Check `--output-file -` with and without `--quiet`. Avoid the real clipboard.
- For TUI changes, test model transitions and affected rendering or idle behavior.
- Check keyboard behavior and rendered colors with and without optional views.
  For example, check Files, Imports and Calls when changing Selection navigation.
  Changes confined to noninteractive CLI output need no TUI shortcuts.

Finish with the shared Rust checks in `AGENTS.md`.

## Completion

Report the checks actually run and the behavior they established. State any relevant checks skipped and why. If a required environment or dependency is unavailable, stop that check and do not report it as passed.
