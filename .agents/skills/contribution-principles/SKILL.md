---
name: contribution-principles
description: "Competence: Implement fixes, features and refactors in code2prompt. Define behavioral expectations and prevent regressions."
metadata:
  kind: "competence"
  internal: "true"
---

# Contributing to code2prompt

## Behavioral expectations

Distinguish observed bugs from inferred expectations. A concrete
failure does not establish a general rule.

- Identify the affected use cases and expected outcomes.
- Check assumptions against existing contracts, documentation
  and tests.
- Consider representative edge cases and define where the
  proposed generalization stops.
- When several behaviors are reasonable, choose a justified
  expectation, make it explicit and express it through a test.
- Seek clarification before expanding the requested scope or
  changing an established public contract without authorization.

When public behavior changes, identify affected documentation,
examples and installation instructions across all interfaces.

## Regression analysis

For bug fixes, reproduce the failure and add a regression test where practical.

Assess the impact on existing behavior, including untested
use cases. Trace affected consumers, defaults and feature
combinations.

For each identified regression, add a test that fails against
the faulty implementation and passes after the correction.

Passing tests verify an implementation against expectations.
The expectations themselves remain subject to review.

## Moving Rust tests

Before moving tests, capture `cargo test --locked -p <package> -- --list`.
Compare afterwards, including feature-gated cases with `--all-features`.
Check assertions and platform guards too, since counts alone can hide lost coverage.

## Reporting

Surface behavioral assumptions, their rationale, associated
tests and unresolved tradeoffs. Identify deliberate scope
boundaries when relevant.

Report regression risks assessed, including when none were
identified, and distinguish executed checks from inspection.
