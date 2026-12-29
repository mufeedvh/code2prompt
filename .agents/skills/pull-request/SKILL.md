---
name: pull-request
description: Prepare or update a code2prompt pull request. Assess behavioral changes, regression coverage and maintainer decisions.
metadata:
  internal: true
---

# Pull requests

Review the complete diff against the target branch, including
changes made by other contributors or agents.

## Behavioral assessment

Apply the regression analysis from `contribute`. Identify new
expectations encoded in the implementation and tests.

Distinguish established contracts, bug fixes, intentional changes
and inferred assumptions. Flag missing regression coverage.
Never invent a rationale for an existing decision.

## Pull request description

Explain the problem and user-visible outcome. Use
[Conventional Comments](https://conventionalcomments.org/)
to surface behavioral decisions:

- `issue (regression)` for a demonstrated regression.
- `question (assumption)` for an expectation requiring maintainer
  judgment.
- `question (breaking-change, blocking)` for proposed breaking changes
  requiring maintainer approval.
- `note (scope)` for relevant boundaries or deferred cases.
- `note (verification)` for regression risks assessed when none
  were identified.

For each regression or assumption, describe the concrete scenario,
expected behavior, rationale, user impact and corresponding test.
Identify reasonable alternatives when relevant.

Justify new dependencies, including alternatives considered
and long-term maintenance implications.

Summarize verification results and disclose unverified behavior.
Omit empty sections and routine implementation details.

Preparing a pull request does not authorize publishing it.
