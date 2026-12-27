---
name: code2prompt-doc
description: Write, review or translate Code2Prompt Starlight documentation and maintain sidebar navigation.
metadata:
  internal: true
---

# Website documentation

Start in `website/src/content/docs/docs/`. Read a neighboring page with the
same reader goal. Use [Diátaxis](https://diataxis.fr/) to choose one purpose.

| Goal | Location and approach |
| --- | --- |
| Learn by doing | `tutorials/` — reproducible exercise with observable results. For comparisons, establish a baseline and vary one option on the same files. See `learn_filters.mdx`. |
| Complete a task | `how_to/` — outcome, prerequisites, steps and success check. Separate alternative installation scopes as in `install.mdx`. |
| Understand why | `explanations/` — explain tradeoffs with examples and link to procedures. |
| Look up behavior | Link to existing reference material, including docs.rs for Rust APIs. Verify names, types, defaults and constraints. |

For new MDX guides and tutorials, use `title` and `description` frontmatter,
a Starlight overview Card and prerequisites before the first step. Link to
installation. Use LinkCard or FileTree where they clarify setup.

Run changed examples in order in a clean project. For feature-dependent
examples such as compression, verify output on a known source file with
`--features entity-map`. The flag can appear in help even without support.

Check sidebar groups and locales in `website/astro.config.mjs`. Mirror English
paths under `website/src/content/docs/<locale>/docs/`. Localize headings and
internal links while preserving executable examples. Respect requested English
review before translation. Finish with `verify-website`.
