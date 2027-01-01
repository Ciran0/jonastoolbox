# Architecture decision records

An ADR records one significant decision: the context, the decision, and its consequences.
They are never rewritten; a later ADR can supersede an earlier one.

| # | Decision | Status |
|---|---|---|
| [0001](0001-leptos-axum.md) | Full-stack Rust with Leptos and Axum | Accepted |
| [0002](0002-sqlite.md) | SQLite with SQLx | Accepted |
| [0003](0003-tool-plugin-model.md) | Tools as crates behind one trait, compile-time registry | Accepted |
| [0004](0004-gdscript-interpreter.md) | A GDScript-subset interpreter in Rust | Accepted |
| [0005](0005-hosting.md) | EU VPS with Docker Compose and Caddy | Accepted |
| [0006](0006-accounts.md) | Teacher-managed accounts without email | Accepted |
| [0007](0007-arm-server-cli.md) | ARM server, set up by cloud-init and driven from the CLI | Accepted |
| [0008](0008-css-renderer.md) | Our own drawing of HTML and CSS, to grade the exercises | Accepted |

## Template

```markdown
# NNNN Title

- Status: Proposed | Accepted | Superseded by NNNN
- Date: YYYY-MM-DD

## Context
What problem, which constraints.

## Decision
What we do.

## Consequences
What becomes easier, what becomes harder, what we must watch.
```
