# Contributing to code2prompt

Read the matching `.agents/skills/<name>/SKILL.md` files directly if your agent
doesn't load them. Combine rows by **affected behavior** as well as file path.
For reviews, use the same criteria and distinguish inspected code from executed checks.

| Work | Skills |
| --- | --- |
| Implement, fix or refactor code and tests | `contribute` and `code2prompt-conventions` |
| Prepare or update a pull request | `pull-request` |
| Review code and tests | `review` and `code2prompt-conventions` |
| `crates/code2prompt-core/`, including templates | `verify-core` |
| `crates/code2prompt/` or CLI/TUI behavior | `verify-cli` |
| `crates/code2prompt-mcp/` or behavior exposed through MCP | `verify-mcp` |
| `crates/code2prompt-python/` or behavior exposed through Python | `verify-python` |
| API docs, comments, READMEs, examples or installation docs outside the website | `document-code` |
| Anything under `website/` | `verify-website` |
| Landing page content, website docs, translations or navigation | `document-website` and `verify-website` |
| Shared manifests, locks or CI | Follow the affected packages and jobs in `.github/workflows/` |

## Working together

- Check `git status --short` and the relevant diff before editing.
  Keep changes scoped. Re-read overlapping edits before integrating
  them and preserve unrelated work.
- Omit comments unless they explain a necessary constraint or intent
  the code cannot express. For useful section boundaries use exactly
  `// ~~~ Title ~~~`.
- Review the final diff, including new files. Run `git diff --check`
  and applicable checks on the combined changes. Report failures
  and skipped checks with reasons.

## Shared Rust checks

For core, CLI or MCP changes run once from the root after targeted tests.
The workspace default members exclude Python, even with all features enabled.

```sh
cargo test --locked
cargo test --locked --all-features
cargo clippy --locked --all-targets --all-features
```

## Maintaining these instructions

Assume agents are competent. Include instructions that convey
project-specific knowledge, change agent decisions or safeguard
critical behavior. Remove generic advice and duplicated guidance.

Keep contributor skills marked `metadata.internal: true` to exclude them from
public discovery. Only `skills/code2prompt/` is for installation. Test its
examples outside this checkout to avoid the local `.c2pconfig`. Check the bundled
template with and without the `entity-map` feature.

When a repeated mistake reveals a missing rule, put it in the owning skill.
Prefer a regression test for product behavior. When changing a process, check
the commands against the manifests and workflows, then try a task that should
trigger the rule and one that should skip it. Remove superseded guidance.
