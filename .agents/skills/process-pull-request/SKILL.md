---
name: process-pull-request
description: "Process: Prepare or update a code2prompt pull request with clear behavioral rationale and verification evidence."
metadata:
  kind: "process"
  internal: "true"
---

# Prepare a pull request

## Objective

Prepare or update a code2prompt pull request that accurately explains the change and gives the maintainer enough evidence to assess it.

## Required competences

- `code2prompt-conventions`
- `contribution-principles`

## Supporting processes

- Activate relevant `verify-*` skills for affected packages and interfaces.

## Conditional competences

- Load `document-code` for documentation outside the website.
- Load `document-website` for website content or navigation changes.

## Procedure

1. Review the complete diff against the target branch, including changes made by other contributors or agents.
2. Assess behavioral changes and regression coverage using `contribution-principles`. Distinguish established contracts, bug fixes, intentional changes and inferred assumptions. Do not invent a rationale for an existing decision.
3. Identify maintainer decisions, including breaking changes, ambiguous expectations and scope boundaries.
4. Summarize verification results and disclose unverified behavior.
5. Write the pull request description using the structure below.

## Pull request description

Explain the problem and user-visible outcome. Use [Conventional Comments](https://conventionalcomments.org/) to surface behavioral decisions:

- `issue (regression)` for a demonstrated regression.
- `question (assumption)` for an expectation requiring maintainer judgment.
- `question (breaking-change, blocking)` for proposed breaking changes requiring maintainer approval.
- `note (scope)` for relevant boundaries or deferred cases.
- `note (verification)` for regression risks assessed when none were identified.

For each regression or assumption, describe the concrete scenario, expected behavior, rationale, user impact and corresponding test. Identify reasonable alternatives when relevant.

Justify new dependencies, including alternatives considered and long-term maintenance implications. Omit empty sections and routine implementation details.

## Completion and stop conditions

The description must communicate the original problem, intended user-visible outcome, architectural approach, important behavioral decisions, regression coverage and verification results. Disclose limitations and unverified behavior.

Preparing a pull request does not authorize publishing, merging or otherwise sending it to an external service. Stop and ask for maintainer judgment when a breaking contract change or unresolved product decision is required.
