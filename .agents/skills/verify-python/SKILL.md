---
name: verify-python
description: Verify the code2prompt_rs extension after binding changes or changes to core behavior used by Python.
metadata:
  internal: true
---

# Verify Python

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
