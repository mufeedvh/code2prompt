---
name: code2prompt
description: "Install or use code2prompt to explore a repository, locate implementations with entity maps, and gather source and tests for changes or reviews."
metadata:
  kind: "competence"
---

# Code2Prompt

Check `code2prompt --version` and `code2prompt --help` once per environment.
Installing this skill adds instructions and a template. Install the CLI separately
if needed. The Python SDK (`code2prompt-rs`) doesn't provide it.

- Known paths or small area? [Read related files together](#read-related-files-together).
- Unknown area? Map it once, then select implementations, callers and tests.
  Reuse the map until relevant source changes.
- For exact text matches or line ranges, use a search or file reader.
  Code2Prompt selects whole files by path.

## Map an unfamiliar area

Run from the target repository. Adapt quoted globs to its layout. For a tree
without source bodies, use the standard CLI.

```sh
code2prompt . --full-directory-tree --exclude '**' --output-file - --quiet
```

A full tree includes excluded paths. Target a subdirectory to shrink it.
Ignore rules still apply and hidden entries are skipped by default.

For symbols, use a build with `entity-map`. Set `CODE2PROMPT_SKILL_DIR` to the
absolute directory of this installed SKILL.md. The [bundled template](assets/code-map.hbs)
lives there. The default template would also print source bodies.

```sh
code2prompt . --include 'src/**' --include 'tests/**' \
  --exclude '**/*.snap' --entity-map \
  --template "$CODE2PROMPT_SKILL_DIR/assets/code-map.hbs" \
  --output-file - --quiet
```

- Extraction needs selected files. Avoid `--exclude '**'` and `--deselected`
  here. Omit includes for unknown layouts and exclude generated or vendor files.
- The map shows names, kinds, parents, line ranges and first lines. A first
  line can contain inline code. Generic `chunk` entries show ranges only.
- `(no extracted entities)` can mean unsupported input or a build without the
  feature, even if help lists the flag. Check a known function or fall back to
  the tree and read the files directly.

## Trace callers and imports

If `code2prompt graph --help` is available and the build includes `entity-map`,
start with a bounded query. Substitute a known function or relative file path.

```sh
code2prompt graph calls . --entry count_tokens --reverse --limit 50 --format json --quiet
code2prompt graph imports . --entry src/main.rs --depth 1 --format json --quiet
```

Check `stats.truncated` before drawing conclusions. An empty caller list can reflect
incomplete static resolution. Confirm important edges in the source.

## Read related files together

```sh
code2prompt . --include 'src/auth/**' --include 'tests/auth/**' \
  --exclude '**/*.snap' --line-numbers --output-file - --quiet
```

- Repeat `--include` or `--exclude` with paths or globs relative to the input
  directory, e.g. `--include 'README.md' --include '**/*.rs'`. Narrow the scope
  if truncated. Use `--hidden` or `--no-ignore` only for intended extra files.
- `--output-file -` sends output to stdout even with clipboard defaults.
  For large results write to a temporary file outside the input directory.
  Add `--output-format json` for structured output. Avoid interactive `--tui`.
- Omit `--quiet` to see the config source and token estimate on stderr.
  Estimates can include selected source even when the map omits it.
- The CLI looks for `.c2pconfig` in the working directory, then user config.
  An explicit input directory overrides configured `path`. Any CLI include
  or exclude replaces both configured pattern lists.

## Install the CLI

For directory trees and source reads choose `cargo install code2prompt --locked`,
`brew install code2prompt` or a [release binary](https://github.com/mufeedvh/code2prompt/releases).

For entity extraction build with Cargo. The CLI embeds sem-core and needs no
separate service.

```sh
cargo install --git https://github.com/mufeedvh/code2prompt \
  --locked --features entity-map code2prompt
```

See the [CLI guide](https://code2prompt.dev/docs/how_to/cli/) for more options.
