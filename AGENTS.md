# Contributing to code2prompt

Read the matching `.agents/skills/<name>/SKILL.md` files directly if your agent
doesn't load them. Combine rows by **affected behavior** as well as file path.
For reviews, use the same criteria and distinguish inspected code from executed checks.

| Work | Skills |
| --- | --- |
| Implement, refactor or review code and tests | `code2prompt-conventions` |
| `crates/code2prompt-core/`, including templates | `verify-core` |
| `crates/code2prompt/` or CLI/TUI behavior | `verify-cli` |
| `crates/code2prompt-python/` or behavior exposed through Python | `verify-python` |
| Public behavior, API docs, comments, READMEs or installation | `documentation` |
| Anything under `website/` | `verify-website` |
| Website docs, translations or navigation | `code2prompt-doc` and `verify-website` |
| Shared manifests, locks or CI | Follow the affected packages and jobs in `.github/workflows/` |

## Working together

- Check `git status --short` and the relevant diff before editing. Keep changes
  scoped. Re-read overlapping edits before integrating them and preserve unrelated work.
- Follow nearby code and tests. Preserve public behavior unless explicitly changed.
  For fixes, reproduce the failure and add a regression test where practical.
- Omit comments unless they explain a necessary constraint or intent the code
  cannot express. For useful section boundaries use exactly `// ~~~ Title ~~~`.
- Review the final diff, including new files. Run `git diff --check` and the
  applicable checks on the combined changes. Report failures and skipped checks
  with reasons. Do not mark work complete until the relevant checks pass.

## Shared Rust checks

For core or CLI changes run once from the root after targeted tests.
The workspace default members exclude Python, even with all features enabled.

```sh
cargo test --locked
cargo test --locked --all-features
cargo clippy --locked --all-targets --all-features
```

## Maintaining these instructions

Keep contributor skills marked `metadata.internal: true` to exclude them from
public discovery. Only `skills/code2prompt/` is for installation. Test its
examples outside this checkout to avoid the local `.c2pconfig`. Check the bundled
template with and without the `entity-map` feature.

When a repeated mistake reveals a missing rule, put it in the owning skill.
Prefer a regression test for product behavior. When changing a process, check
the commands against the manifests and workflows, then try a task that should
trigger the rule and one that should skip it. Remove superseded guidance.
