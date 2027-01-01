---
name: verify-website
description: "Process: Build and check the Astro website after changes to pages, components, content, navigation or dependencies."
metadata:
  kind: "process"
  internal: "true"
---

# Verify website

## Objective

Determine whether the changed Astro website builds and presents affected
routes and examples correctly.

## Required competences

- `code2prompt-conventions`
- `contribution-principles`

## Procedure

Work in `website/`. Use Node as configured in `.github/workflows/website.yml`
and pnpm from `package.json` (`packageManager`). If dependencies are missing
or package metadata or lockfile changed, run `pnpm install --frozen-lockfile`.
Run `pnpm build` for every site change. Keep generated `dist/` out of commits.

- Inspect affected routes in the build, including relevant localized copies.
  Follow sidebar and in-page links to their generated anchors. Check rendered
  code fences, template expressions and literal dollar signs in changed examples.
- For layout or styling, check narrow and wide viewports with `pnpm preview`.
  Use `pnpm dev` for live iteration.

## Completion

Report the checks actually run and the behavior they established. State any relevant checks skipped and why. If a required environment or dependency is unavailable, stop that check and do not report it as passed.
