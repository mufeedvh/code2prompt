---
name: verify-core
description: Verify changes under crates/code2prompt-core.
metadata:
  internal: true
---

# Verify core

Run all commands from the repository root.

## Targeted testing

Run the relevant test suite first for faster feedback. Replace `<domain>`
and `<module>` with the test target and module names.

```bash
cargo test -p code2prompt_core --test <domain>
cargo test -p code2prompt_core --test <domain> <module>::
```

During structural test refactors, verify that existing test cases,
assertions, platform conditions, and feature coverage are preserved.
Compare test inventories before and after restructuring.

```bash
cargo test -p code2prompt_core -- --list
```

Targeted tests complement the full verification suite.

## Full verification

```bash
cargo test
cargo clippy --all-targets --all-features
```

If `entity-map` runtime behavior changed, also run:

```bash
cargo test --all-features
```

Check that presentation logic did not leak into core, ordering stays deterministic,
fallbacks and features still work, and changed behavior has a regression test when
practical. Report failed checks explicitly.
