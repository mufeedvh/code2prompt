---
name: documentation
description: Maintain code2prompt API docs, comments, READMEs and examples when public behavior or installation changes.
metadata:
  internal: true
---

# Documentation

Trace the change to its readers. Check affected flags, defaults, serialized
config, template variables, feature gates and installation instructions against
the implementation. Update matching examples in the root or Python README,
public skill and website where applicable. Use `code2prompt-doc` for site content.

- For CLI syntax run `cargo run --locked --quiet -- --help`. For behavior run
  the documented command in an isolated fixture. Check feature names against
  the package manifest and test optional capabilities on known input.
- Use `//!` for module boundaries and `///` for public contracts, errors or
  runnable examples. Keep section markers out of rustdoc. Avoid change history,
  review dialogue and explanations of discarded approaches in source.
- Run the relevant package checks for changed examples, including Rust doctests.
  When a translation is out of scope, identify affected copies in the handoff.
