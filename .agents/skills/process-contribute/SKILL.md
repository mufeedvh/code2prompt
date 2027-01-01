---
name: process-contribute
description: "Process: Implement code2prompt fixes, features and refactors with explicit behavioral expectations and appropriate verification."
metadata:
  kind: "process"
  internal: "true"
---

# Contribute to code2prompt

## Objective

Implement bug fixes, features and refactors while preserving
code2prompt's architectural coherence and behavioral contracts.

## Required competences

- `code2prompt-conventions`
- `contribution-principles`

## Supporting processes

- Activate relevant `verify-*` skills for affected packages and interfaces.
- Use `process-pull-request` when preparing or updating a pull request.

## Conditional competences

- Load `document-code` for documentation outside the website.
- Load `document-website` for website content or navigation changes.

## Procedure

## 1. Understand the request

Inspect the relevant issue, discussion and existing implementation.

Determine:

- What problem is being solved?
- Who is affected?
- What behavior currently exists?
- What behavior is expected?
- Why is the proposed change appropriate?
- What is explicitly outside the scope?

Use `code2prompt-conventions` and `contribution-principles`.

Do not assume that the proposed implementation is necessarily
the right solution.

If the expected behavior is ambiguous or requires a change
to an established public contract, seek maintainer clarification.

## 2. Define behavioral expectations

Before implementing:

- Identify affected user workflows.
- Describe the intended behavior.
- Identify existing contracts that must be preserved.
- Identify reasonable alternatives.
- Consider edge cases and feature combinations.
- Define where the expected behavior stops applying.

Distinguish observed bugs from inferred expectations.

A concrete failure does not establish a general rule.

When several behaviors are reasonable, justify the selected
expectation and make it explicit.

## 3. Design the solution

Use `code2prompt-conventions` to establish the appropriate
architectural boundaries.

Consider:

- The smallest sufficient implementation.
- Existing abstractions and reusable behavior.
- Invariants and invalid states.
- Public API and compatibility implications.
- Dependencies and their maintenance costs.
- Effects on downstream consumers.

Avoid speculative generality and unnecessary indirection.

Do not introduce breaking changes without explicit
maintainer approval.

## 4. Implement and test

Implement the change in the appropriate component.

For bug fixes:

- Reproduce the original failure.
- Add a regression test where practical.
- Verify that the test fails against the faulty implementation.
- Verify that it passes after the correction.

For features:

- Test the intended behavior.
- Cover representative edge cases.
- Test relevant combinations with existing functionality.
- Verify that unrelated behavior remains unchanged.

Tests must validate justified behavioral expectations,
not merely encode the current implementation.

Use the relevant `verify-*` skills.

## 5. Verify implementation against intention

Compare what was originally intended with what the code
actually implements.

Check that:

- All stated behavioral expectations are satisfied.
- Edge cases have been addressed or explicitly scoped out.
- Tests exercise the intended behavior.
- No unintended behavioral changes were introduced.
- Existing consumers remain compatible.
- Documentation and examples reflect the new behavior.

For changes affecting public behavior, check all relevant
interfaces and downstream consumers.

Distinguish executed checks from code inspection.

Never claim verification that was not performed.

## 6. Document the contribution

Explain:

- The problem being addressed.
- Why the change is necessary.
- The chosen solution and its rationale.
- Important alternatives and tradeoffs.
- Expected behavior and edge cases.
- Tests and verification performed.
- Known limitations or deferred cases.

Use `document-code` and `document-website` when applicable.

Keep documentation consistent with the implementation.

## 7. Prepare the contribution

When preparing a PR, use the `process-pull-request` skill.

The PR description should communicate:

- The original problem.
- The intended user-visible outcome.
- The architectural approach.
- Important behavioral decisions.
- Regression coverage.
- Verification results.
- Known limitations.

Use Conventional Comments terminology when discussing
behavioral decisions.

Preparing a contribution does not authorize publishing
or merging it.

## Completion

Deliver the scoped implementation with its rationale, behavioral expectations,
regression coverage, documentation updates and verification results. Report
assumptions, limitations and checks not performed. Stop for maintainer judgment
when the requested behavior is ambiguous or a public contract change is not
authorized.

The goal is not merely to make tests pass.
The implementation, its documented rationale, behavioral
expectations and verification must agree.

## Principles

- Understand the problem before implementing.
- Make behavioral expectations explicit.
- Prefer the simplest sufficient solution.
- Establish invariants at appropriate boundaries.
- Test behavior, not implementation details.
- Ensure the implementation matches its stated intention.
- Preserve architectural and behavioral coherence.
- Disclose uncertainty and unverified assumptions.
