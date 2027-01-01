---
name: document-website
description: "Competence: Write or review Code2Prompt landing page content, write or translate Starlight documentation and maintain sidebar navigation."
metadata:
  kind: "competence"
  internal: "true"
---

# Website content

## Editorial direction

The landing page introduces Code2Prompt to prospective users.
Explain what it does, why it matters and how it improves their
workflow. Demonstrate value through concrete examples and guide
visitors toward installation and relevant documentation.

Keep detailed procedures and technical explanations in the
documentation. Write each page around a specific reader goal.

## Starlight documentation

Start in `website/src/content/docs/docs/`. Follow neighboring
pages with the same reader goal.

### Content structure

Use three [Diátaxis](https://diataxis.fr/) categories. Choose one
purpose per guide.

- `tutorials/` — Learning through reproducible exercises with
  observable results. For comparisons, establish a baseline
  and vary one option on the same input.
- `how_to/` — Task-oriented instructions with prerequisites,
  steps and a success check.
- `explanations/` — Concepts, design decisions and tradeoffs.
  Link to relevant procedures.

Keep API reference external. Link to the
[Rust API on docs.rs](https://docs.rs/code2prompt_core/).

### Page layout

Use `title` and `description` frontmatter. For new guides and
tutorials, include an overview Card, prerequisites and an
installation link. Use LinkCard and FileTree where appropriate.

### Examples

Run changed examples in order in a clean project. Verify
feature-dependent behavior against known input. CLI help may
advertise flags unavailable without the corresponding feature.

### Localization

Check sidebar groups and locales in `website/astro.config.mjs`.
Mirror English paths under `website/src/content/docs/<locale>/docs/`.

Localize headings and internal links while preserving executable
examples. Respect requested English review before translation.
Identify affected translations left out of scope.

Finish with `verify-website`.
