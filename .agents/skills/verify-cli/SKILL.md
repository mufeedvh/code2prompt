---
name: verify-cli
description: Check code2prompt flags, configuration precedence, output routing and TUI behavior.
metadata:
  internal: true
---

# Verify CLI and TUI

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
