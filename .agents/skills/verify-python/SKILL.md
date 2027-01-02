---
name: verify-python
description: "Process: Verify the code2prompt_rs extension after binding changes or changes to core behavior used by Python."
metadata:
  kind: "process"
  internal: "true"
---

# Verify Python

## Objective

Determine whether the Python extension exposes the expected signatures,
conversions, errors and packaging behavior.

## Required competences

- `code2prompt-conventions`
- `contribution-principles`

## Procedure

From `crates/code2prompt-python/` run against the local extension.

```sh
uv sync --locked
uv run --locked python --version
uv run --locked pytest --quiet
```

Check PyO3 signatures, defaults, conversions in both directions and exceptions
through the public Python API. For native inputs outside `tool.uv.cache-keys`
in `pyproject.toml` (including `src/*.hbs` in core), force a fresh build with
`uv sync --locked --reinstall-package code2prompt-rs` before testing.

Report the interpreter tested. For packaging or compatibility changes follow
the Python matrix in `.github/workflows/ci.yml`, including its release wheel
check on the minimum version, `uv run --locked maturin build --release --out ../../dist`.

## Completion

Report the checks actually run and the behavior they established. State any relevant checks skipped and why. If a required environment or dependency is unavailable, stop that check and do not report it as passed.
