# JonasToolbox — notes for AI-assisted sessions

Rust web app (Leptos SSR + hydration on Axum, SQLite via SQLx) that hosts classroom tools for
a secondary school teacher. Read `docs/src/architecture.md` before structural changes.

## Rules

- Crate boundaries (see docs/src/architecture.md › Dependency rules):
  engines (`tools/*/engine`) are pure Rust, no Leptos/SQLx/`jt-*`; tool UI crates depend only
  on `jt-tool-api` and their engine; only `jt-db` contains SQL; the tool registry
  (`crates/jt-app/src/tools/registry.rs`) is the one place that lists tools.
- Every server function checks access on the server first (`require_teacher` or
  `require_tool_access`). Never rely on hiding UI.
- Never trust scores sent by the browser: validate, re-check with the engine where it matters.
- Anything a student submits needs a bounded size, time and memory on the server (GDScript:
  `engine/src/meter.rs`; HTML/CSS: limits in each module of its engine; heavy work: `jt_tool_api::server::run_heavy`).
- Colours only through the custom properties at the top of `style/main.css`.
- Leptos hydration: create `Resource`s only at the top level of page components (never in
  `Suspense`/`Transition` children or closures); pages never redirect — the server page guard
  (`jt-server/src/routes.rs`) does. See docs/src/architecture.md › The resource rule.
- Dynamic SQL needs `sqlx::AssertSqlSafe` plus a comment saying why it is safe.
- Doc comments on all public items; `//!` header per module; comments explain why.
- No `unsafe`, no `unwrap` outside tests without a justifying comment.
- Code and technical docs in English; UI strings in French via i18n keys.
- Released migrations are never edited.
- Student data is personal data of minors: never commit databases, exports or `.env` files;
  no third-party scripts, fonts or CDNs.
- Behaviour change → update the book page in the same change; big decision → new ADR.

## Infrastructure

- Live state (server, IPs, DNS, secrets, what is not done yet): `deploy/RUNBOOK.md` ›
  Current infrastructure. Keep that table and `docs/src/hosting.md` up to date when
  something changes on the server.
- Hetzner CAX11 **ARM** server; images are `linux/arm64`. Managed from the admin PC with
  `hcloud` (context `jonastoolbox`), `gh`, and `ssh admin@<ip>` through Windows OpenSSH
  (`C:\Windows\System32\OpenSSH\ssh.exe`, which uses the Windows ssh-agent).
- Release model: merge to `main` → staging; tag `vX.Y.Z` → production (ADR 0005, 0007,
  `docs/src/ci-cd.md`).
- Work on staging/dev; on production only deploy, logs and backups, each approved by the
  teacher. Never read or copy student data; the teacher creates passwords.

## Workflow

- Work on a branch; commit locally; push and open/update the PR only when a sizeable batch is
  ready (CI runs on PRs) or when asked.
- `cargo xtask ci` must pass before pushing.
- Docker is not available on the development PC; local runs use `cargo leptos watch`.
- Local demo data: `cargo run -p jt-server -- seed-demo` (random passwords, printed once).
