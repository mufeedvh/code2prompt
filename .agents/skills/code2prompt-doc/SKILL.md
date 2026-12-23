---
name: code2prompt-doc
description: Write, review, organize, and translate Code2Prompt website documentation using Diátaxis and Astro Starlight. Use for tutorials, how-to guides, explanations, reference links, and documentation navigation.
metadata:
  internal: true
---

# Code2Prompt website documentation

Start in `website/src/content/docs/docs/` for English. Read a neighboring page
of the same type and check its sidebar entry in `website/astro.config.mjs`.
Use the [Diátaxis framework](https://diataxis.fr/) to choose the page's purpose.

| Reader's goal | Section | Approach |
| --- | --- | --- |
| Learn by doing | Tutorials, `tutorials/` | Guide a beginner through a reproducible exercise with observable results. |
| Accomplish a task | How-To Guides, `how_to/` | Give a working procedure, a success check, and relevant alternatives. |
| Understand why something works | Explanations, `explanations/` | Explain concepts and tradeoffs with examples. Link to procedures. |
| Look up precise behavior | Reference | Link to the existing reference, including docs.rs for Rust APIs. Check names, types, defaults, and constraints against the implementation. |

Keep each page focused on one goal. Link to related pages for other goals.

## Tutorials

Use `tutorials/learn_filters.mdx` and `tutorials/configuration.mdx` as models.
Start new tutorials with this Starlight structure, adapting the text to the task.

```mdx
---
title: Explore a codebase with compression and entity maps
description: Locate a function and check its implementation with Code2Prompt.
---

import { Card } from "@astrojs/starlight/components";

<Card title="Tutorial Overview">
  Explain what the feature does in plain language, why it helps, and what
  readers will learn. Save the sample project for the exercise.
</Card>

---

## Prerequisites

List the tools, build features, and starting files readers need.

---
```

Link to the installation guide. Give a working check for optional capabilities.
For sem-powered examples, show how to build with `--features entity-map` and
verify the result on a known source file. Seeing a flag in `--help` alone
does not establish that the binary includes the feature.

For CLI tutorials comparing options, follow the full progression in
`tutorials/learn_filters.mdx`. Link to setup with `LinkCard`. In “Setting Up
the Environment”, give a copyable script and show its output with `FileTree`.
Explain general usage, then start with default behavior. Reuse the same files
for numbered cases, each with a command and a “Result” subsection showing
what changed. End with a summary and a short exercise. Verify the examples
in order from a clean directory.

## How-to guides

Follow `how_to/install.mdx` or `how_to/config.mdx`. Use MDX frontmatter with
`title` and `description`, then a Starlight `<Card title="Guide Overview">`
stating the outcome. Put required tools before the first step. Separate
alternative installation scopes and give a command or observation that
confirms success. Keep troubleshooting tied to the task.

## Integration and review

- Use the existing sidebar groups and route conventions. Check links and heading
  anchors after changing headings. Use Starlight components in MDX.
- Run CLI examples in a temporary project with the documented features. Check
  rendered output, especially literal dollar signs, templates, and code fences.
- For translations, mirror the English path under
  `website/src/content/docs/<locale>/docs/`. Localize headings and internal
  links, preserve executable examples, and check the generated anchors.
  If English review was requested first, wait for approval before translating.
- Follow `verify-website` for the production build. For a live review, run
  `pnpm run dev` from `website/` and verify the requested pages.
