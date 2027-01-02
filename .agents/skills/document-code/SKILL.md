---
name: document-code
description: "Competence: Maintain code2prompt API documentation, source comments, READMEs, examples and installation instructions outside the website."
metadata:
  kind: "competence"
  internal: "true"
---

# Code documentation

Check documented behavior against the implementation, including
defaults, serialized configuration, template variables, feature
gates and installation requirements.

- Use `// ~~~ Title ~~~` to separate logical sections when a short
  heading makes the code easier to scan.
- Use `//!` for module documentation and `///` for public contracts,
  errors and runnable examples. Keep section markers out of rustdoc.
- Explain constraints and design decisions that cannot be inferred
  from the code. Avoid change history and review dialogue.
- Verify CLI syntax against `--help` and MCP arguments against
  advertised tool schemas.
- Run documented examples in isolated fixtures. Verify optional
  capabilities against known input with the relevant features enabled.
- Run applicable package checks, including Rust doctests.

Keep affected READMEs and the public skill consistent with the
documented behavior.
