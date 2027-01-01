<div align="center">
  <a href="https://code2prompt.dev">
    <img align="center" width="550px" src="https://github.com/mufeedvh/code2prompt/blob/main/.assets/logo_dark_v0.0.2.svg?raw=true" alt="Code2prompt"/>
  </a>
  <br>
  <h3>Convert your codebase into a single LLM prompt.</h3>
</div>

<p align="center">
  <a href="https://code2prompt.dev"><b>Website</b></a> •
  <a href="https://code2prompt.dev/docs/welcome/"><b>Documentation</b></a> •
  <a href="https://discord.com/invite/ZZyBbsHTwH"><b>Discord</b></a>
</p>

<div align="center">

[![License](https://img.shields.io/github/license/mufeedvh/code2prompt.svg?style=flat-square)](https://github.com/mufeedvh/code2prompt/blob/master/LICENSE)
[![Crates.io](https://img.shields.io/crates/v/code2prompt.svg?style=flat-square)](https://crates.io/crates/code2prompt)
[![PyPI](https://img.shields.io/pypi/v/code2prompt-rs?style=flat-square&logo=pypi&logoColor=white)](https://pypi.org/project/code2prompt-rs/)
[![CI](https://github.com/mufeedvh/code2prompt/actions/workflows/ci.yml/badge.svg?style=flat-square)](https://github.com/mufeedvh/code2prompt/actions)
[![Discord](https://img.shields.io/discord/1342336677905039451?style=flat-square&logo=discord&logoColor=white)](https://discord.com/invite/ZZyBbsHTwH)
[![Docs.rs](https://img.shields.io/docsrs/code2prompt_core?logo=docsdotrs&label=docs.rs)](https://docs.rs/crate/code2prompt_core/latest)
[![Crates.io Downloads](https://img.shields.io/crates/d/code2prompt.svg?style=flat-square)](https://crates.io/crates/code2prompt)
[![GitHub Stars](https://img.shields.io/github/stars/mufeedvh/code2prompt?style=social)](https://github.com/mufeedvh/code2prompt)

</div>

---

<h1 align="center">
  <a href="https://code2prompt.dev"><img src="https://github.com/mufeedvh/code2prompt/blob/main/.assets/demo.gif?raw=true" alt="code2prompt demo"></a>
</h1>

![Flow Diagram](https://github.com/mufeedvh/code2prompt/blob/main/.assets/flow_diagram.png?raw=true)

**Code2Prompt** is a powerful context engineering tool designed to ingest codebases and format them for Large Language Models. Whether you are manually copying context for ChatGPT, building AI agents via Python, or running a MCP server, Code2Prompt streamlines the context preparation process.

## ⚡ Quick Install

### Cargo

```bash
cargo install code2prompt 
```

To enable optional Wayland support (e.g., for clipboard integration on Wayland-based systems), use the `wayland` feature flag:

```bash
cargo install --features wayland code2prompt
```

### Homebrew

```bash
brew install code2prompt
```

### SDK with pip 🐍

```bash
pip install code2prompt-rs
```

## 🚀 Quick Start

Once installed, generating a prompt from your codebase is as simple as pointing the tool to your directory.

**Basic Usage**: Generate a prompt from the current directory. Output goes to stdout by default; use `-c` to copy it to the clipboard.

```sh
code2prompt .
```

**Save to file**:

```sh
code2prompt path/to/project --output-file prompt.txt
```

### Explore calls and imports

Build from this checkout with `cargo build --locked -p code2prompt --features entity-map`.
Use the resulting binary to trace callers, inspect nearby functions or map file imports.

```sh
./target/debug/code2prompt graph calls . --entry main --depth 2
./target/debug/code2prompt graph calls . --entry count_tokens --reverse --dfs --limit 50 --format json
./target/debug/code2prompt graph imports . --entry src/main.rs -o imports.mmd
```

Omit `--entry` to export the complete graph. With an entry, traversal follows outgoing
edges breadth-first by default. Use `--both` for both directions. Paths are relative to
the input directory. Graphs use the usual selection filters and default to Mermaid on
stdout. Static analysis can miss dynamic or ambiguous calls.

### Compose a prompt in the terminal

Run `code2prompt . --tui` in a project or a folder of notes. Use `Tab` or `1`–`4` to
switch steps. Press the red initial of a view (with or without Shift) to open it,
or cycle with `[` and `]`. Search and editing fields keep typed letters.

| Step | Shortcuts |
| --- | --- |
| Selection | `f` Files, `i` Imports, `c` Calls (graphs require `entity-map`) |
| Composition | `c` Components, `s` Settings, `t` Template |
| Output | `c` Copy, `s` Save |
| Analysis | `o` Overview, `c` Components, `t` Token Map, `e` Extensions. Use ←/→ or `h`/`l` to cycle and ↑/↓ or `k`/`j` to scroll. |

1. **Selection** — Press Space to toggle files. With the `entity-map` build above,
   open Imports or Calls, press `/` to search and Enter to focus a result. Use the
   arrows to explore neighbors, Backspace to go back and `x` to switch between
   a file and its functions. Space toggles the entire file.
2. **Composition** — In Generated mode, toggle sections with Space. Settings controls
   the tokenizer and output format. In Template, press `p` for the prompt library,
   `e` to edit Handlebars, `v` for variables and `w` to save a template.
   Press Esc to finish editing. Use `m` in Components or Template to switch
   between Generated and your Custom draft.
3. **Output** — Press Enter to generate, `c` to copy or `s` to save the prompt.
4. **Analysis** — Inspect the last output's token count, estimated section costs
   and the distribution of tokens across input files and extensions.

Exploring a graph does not add it to the prompt. Enable it in Components and use
`o` to choose Project (all eligible files), Selected (selected files) or Focus
(the neighborhood of the entry chosen in Selection). For Focus, use `d` for
direction, `w` for BFS or DFS, `+`/`-` for depth and `b` for the node limit.
Use `f` in Components or `m` in Selection for Mermaid or JSON, `e` to export the graph alone and `y` to copy it.
Custom templates can reference enabled graphs with `{{{import_graph}}}` and
`{{{call_graph}}}`. Press `r` in a graph view to reindex after source changes.

## 🤖 Agent Skill

Teach your coding agent to install and use code2prompt for repository navigation
and scoped context gathering with the [Skills CLI](https://github.com/vercel-labs/skills):

```sh
npx skills add mufeedvh/code2prompt
```

The [code2prompt skill](skills/code2prompt/SKILL.md) helps agents reduce exploration
round trips: inspect a compact map of functions and classes using `sem-core`, then
read relevant source files and tests together. It includes a map template and
installation instructions for the optional `entity-map` feature, with a directory
map fallback for standard builds. The code2prompt CLI is installed separately.

The installer adds the skill folder and its template to your agent. It may clone
the repository temporarily to retrieve them; the rest of the repository is not
installed as part of the skill.

To install it globally for a specific agent, for example Codex:

```sh
npx skills add mufeedvh/code2prompt --skill code2prompt --agent codex --global
```

## 🌐 Ecosystem

Code2Prompt is more than just a CLI tool. It is a complete ecosystem for codebase context.

| 🧱 Core Library <br><img src="https://img.shields.io/badge/Rust-FF6700?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Core Badge"/> | 💻 CLI Tool <br><img src="https://img.shields.io/badge/Terminal-2C3E50?style=for-the-badge&logo=gnu-bash&logoColor=white" alt="CLI Badge"/> | 🐍 Python SDK <br><img src="https://img.shields.io/badge/Python-3776AB?style=for-the-badge&logo=python&logoColor=white" alt="Python SDK Badge"/> | 🤖 MCP Server <img src="https://img.shields.io/badge/Agentic%20Flow-7E57C2?style=for-the-badge&logo=server&logoColor=white" alt="MCP Server Badge"/> |
| :---: | :---: | :---: | :---: |
| The internal, high-speed library responsible for secure file traversal, respecting `.gitignore` rules, and structuring Git metadata. | Designed for humans, featuring both a minimal CLI and an interactive TUI. Generate formatted prompts, track token usage, and outputs the result to your clipboard or stdout. | Provides fast Python bindings to the Rust Core. Ideal for AI Agents, automation scripts, or deep integration into RAG pipelines. Available on PyPI. | Run Code2Prompt as a local service, enabling agentic applications to read your local codebase efficiently without bloating your context window. |

## 📚 Documentation

Check our online [documentation](https://code2prompt.dev/docs/welcome/) for detailed instructions

## ✨ Features

Code2Prompt transforms your entire codebase into a well-structured prompt for large language models. Key features include:

- **Terminal User Interface (TUI)**: Interactive terminal interface for configuring and generating prompts
- **Smart Filtering**: Include/exclude files using glob patterns and respect `.gitignore` rules
- **Flexible Templating**: Customize prompts with Handlebars templates for different use cases
- **Automatic Code Processing**: Convert codebases of any size into readable, formatted prompts
- **Token Estimates**: Estimate prompt size using parallel per-file token counts and estimated template overhead, including optional line numbers. The full rendered prompt is not re-tokenized, and the estimate excludes the JSON output envelope.
- **Smart File Reading**: Simplify reading various file formats for LLMs (CSV, Notebooks, JSONL, etc.)
- **Git Integration**: Include diffs, logs, and branch comparisons in your prompts
- **Blazing Fast**: Built in Rust for high performance and low resource usage

Stop manually copying files and formatting code for LLMs. Code2Prompt handles the tedious work so you can focus on getting insights and solutions from AI models.

## Alternative Installation

Refer to the [documentation](https://code2prompt.dev/docs/how_to/install/) for detailed installation instructions.

### Binary releases

Download the latest binary for your OS from [Releases](https://github.com/mufeedvh/code2prompt/releases).

### Source build

Requires:

- [Git](https://git-scm.org/downloads), [Rust](https://rust-lang.org/tools/install) and `Cargo`.

```sh
git clone https://github.com/mufeedvh/code2prompt.git
cd code2prompt/
cargo install --path crates/code2prompt
```

## ⭐ Star Gazing

[![Star History Chart](https://star-history.dera.page/svg?repos=mufeedvh/code2prompt&type=Date)](https://star-history.dera.page/#mufeedvh/code2prompt&Date)

## 📜 License

Licensed under the MIT License, see <a href="https://github.com/mufeedvh/code2prompt/blob/master/LICENSE">LICENSE</a> for more information.

## Liked the project?

If you liked the project and found it useful, please give it a :star: !

## 👥 Contribution

See the [contribution guide](CONTRIBUTING.md) for development and testing instructions.

Ways to contribute:

- Suggest a feature
- Report a bug
- Fix something and open a pull request
- Help me document the code
- Spread the word
