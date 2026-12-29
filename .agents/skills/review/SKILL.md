---
name: review
description: Review code2prompt changes for regressions, behavioral assumptions, architectural consistency and test coverage.
metadata:
  internal: true
---

# Reviewing contributions

Assess changes independently of the contributor's explanation.
Use the relevant conventions and verification skills.

## Behavioral review

- Reconstruct the intended behavior from the diff, existing
  contracts, documentation and tests.
- Challenge inferred expectations and identify reasonable
  alternatives, overlooked use cases and excessive generalizations.
- Check whether new tests encode justified expectations or
  accidentally preserve implementation details.
- Look for regressions beyond existing test coverage, including
  downstream consumers and feature combinations.

## Findings

Use [Conventional Comments](https://conventionalcomments.org/).

- `issue` for demonstrated defects or contract violations.
- `question` for assumptions requiring maintainer judgment.
- `suggestion` for optional improvements.

Describe the concrete scenario, observable impact and supporting
evidence. Distinguish demonstrated failures from potential risks.
Identify missing regression tests and propose their expected behavior.

Prioritize findings by impact. Avoid speculative objections,
personal style preferences and redundant feedback.
