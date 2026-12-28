# code2prompt-mcp

An MCP (Model Context Protocol) server for [Code2Prompt](https://code2prompt.dev), written in Rust on top of the official [`rmcp`](https://crates.io/crates/rmcp) SDK. It exposes code2prompt as tools for LLM assistants (Claude Desktop, Cursor, Cline, ...) and delegates all codebase processing to `code2prompt-core`, so generated prompts are identical to the CLI.

This replaces the Python MCP server (`code2prompt-mcp` on PyPI) with a single native binary.

## Tools

| Tool | Description |
| --- | --- |
| `code2prompt` | Render an LLM-ready prompt for a file or directory. Returns the prompt as text plus structured metadata (`token_count`, `files`, `directory_name`, `model_info`). |
| `list_files` | List the files a path would select (with the source tree), without rendering a full prompt. |

### `code2prompt` arguments

| Argument | Type | Default | Description |
| --- | --- | --- | --- |
| `path` | string | **required** | File or directory to analyze. |
| `include` | string[] | all files | Glob patterns to include, e.g. `["**/*.rs"]`. |
| `exclude` | string[] | none | Glob patterns to exclude, e.g. `["tests/**"]`. |
| `output_format` | `markdown` \| `xml` \| `json` | `markdown` | Output format of the prompt. |
| `line_numbers` | bool | `false` | Number the code lines. |
| `absolute_path` | bool | `false` | Use absolute paths in the output. |
| `no_codeblock` | bool | `false` | Do not wrap code in Markdown fences. |
| `full_directory_tree` | bool | `false` | Show the full tree, ignoring include/exclude. |
| `hidden` | bool | `false` | Include hidden files and directories. |
| `follow_symlinks` | bool | `false` | Follow symbolic links. |
| `diff` | bool | `false` | Include the git diff (HEAD vs index). |
| `sort` | `name_asc` \| `name_desc` \| `date_asc` \| `date_desc` | `name_asc` | File sort order. |
| `encoding` | `o200k_base` \| `cl100k_base` \| `p50k_base` \| `p50k_edit` \| `r50k_base` | `cl100k_base` | Tokenizer used for the token count. |
| `template` | string | default template | Custom Handlebars template overriding the default. |

`list_files` accepts the selection arguments (`path`, `include`, `exclude`, `hidden`, `follow_symlinks`, `full_directory_tree`).

## Running

```sh
cargo run -p code2prompt-mcp --release
```

The server speaks MCP over stdio. Logs go to stderr; stdout is reserved for the protocol.

## Configuration example

```json
{
  "mcpServers": {
    "code2prompt": {
      "command": "code2prompt-mcp"
    }
  }
}
```

## Example

> "Use the code2prompt tool on `/path/to/project`, include only `**/*.py`, exclude `tests/**`, and give me the prompt."

```json
{
  "name": "code2prompt",
  "arguments": {
    "path": "/path/to/project",
    "include": ["**/*.py"],
    "exclude": ["tests/**"]
  }
}
```
