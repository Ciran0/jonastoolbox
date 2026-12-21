# Architecture

## Overview

JonasToolbox is a single Rust web application. One server binary does everything: it serves
pages, answers API calls, checks permissions and talks to the database. The same Rust UI
code also runs in the browser, compiled to WebAssembly.

```text
 Browser (student / teacher)
 ┌──────────────────────────────────────────────┐
 │ HTML rendered by the server, then "hydrated"  │
 │ by the WASM bundle: Leptos components,        │
 │ tool engines (typing, circuits, GDScript...)  │
 └───────────────┬──────────────────────────────┘
                 │ HTTPS (pages + server functions)
 ┌───────────────▼──────────────┐
 │ Caddy: TLS, compression      │   VPS in the EU (Docker Compose)
 └───────────────┬──────────────┘
 ┌───────────────▼──────────────────────────────┐
 │ jt-server (Axum)                              │
 │  - session + auth middleware                  │
 │  - Leptos SSR and server functions            │
 │  - tool access guard                          │
 │  - static assets (WASM, CSS, fonts)           │
 └───────────────┬──────────────────────────────┘
                 │ SQLx
 ┌───────────────▼──────────────┐      nightly encrypted backup
 │ SQLite database (one file)   │ ───────────────────────────► EU object storage
 └──────────────────────────────┘
```

### Where code runs

Leptos compiles the UI crates twice:

- with the **`ssr`** feature for the server: renders HTML and executes *server functions*
  (Rust functions marked `#[server]` that the browser calls over HTTP);
- with the **`hydrate`** feature for the browser: makes the page interactive.

A server function is written once and called like a normal async function from a component;
Leptos generates the HTTP endpoint and the client stub. Code that touches the database or
secrets only compiles into the server build.

**Interactive tools run in the browser.** Typing, memory games, the circuit simulator and the
GDScript interpreter all execute client-side, so they feel instant and the server stays cheap.
The browser sends *results* (a finished exercise, a solved level) to the server through server
functions. The server never trusts a score blindly: it validates ranges and, where it matters,
re-checks the result with the same engine (engines are plain Rust, so they compile for both).

## Repository layout (Cargo workspace)

```text
jonastoolbox/
├── Cargo.toml                 # workspace: members, shared dependency versions, lints
├── crates/
│   ├── jt-core/               # domain types and rules: User, Role, Class, permissions. No IO.
│   ├── jt-db/                 # SQLx repositories (the only crate that writes SQL)
│   ├── jt-services/           # use cases: login, classes, students, tool access, demo seed.
│   │                          #   Plain async Rust, no Leptos, tested without a browser
│   ├── jt-tool-api/           # the contract between the app and tools (Tool trait, manifests,
│   │                          #   activity records, access guard helpers)
│   ├── jt-app/                # Leptos app shell: routing, layout, login, student home,
│   │                          #   teacher dashboard, class management; tools/registry.rs
│   ├── jt-frontend/           # the WASM entry point: hydrates jt-app in the browser
│   └── jt-server/             # the binary: config, Axum router, page guard, CLI commands
├── tools/
│   ├── typing/
│   │   ├── engine/            # crate jt-typing-engine: pure logic, no Leptos, no SQL
│   │   └── ui/                # crate jt-typing: Leptos pages, server functions, stats view
│   ├── memory/{engine,ui}
│   ├── gdscript/{engine,ui}
│   └── circuits/{engine,ui}
├── migrations/                # SQL migrations, embedded in the binary, run at startup
├── content/                   # lesson/level data files (TOML/Markdown), per tool
├── xtask/                     # `cargo xtask new-tool <name>` and other dev automation
├── e2e/                       # end-to-end browser tests (Playwright)
├── docs/                      # this book
├── Dockerfile                 # production image (built by GitHub Actions)
├── deploy/                    # docker-compose.yml, Caddyfile, deploy/backup scripts, RUNBOOK
└── .github/workflows/         # CI/CD
```

### Dependency rules

Arrows mean "depends on". Lower layers never depend on higher ones.

```text
      jt-server        jt-frontend (WASM)
          └──────┬───────────┘
               jt-app ─────────────────────┐
                 │                         │
            jt-tool-api ◄──── jt-typing, jt-memory, ... (tool UI crates)
                 │                         │
            jt-services               jt-*-engine (pure)
                 │
               jt-db
                 │
              jt-core
```

`jt-services`, `jt-db` and everything server-only are behind the `ssr` feature: the browser
bundle never contains SQL, password hashing or session code.

- **Engines depend on nothing project-specific.** They are ordinary Rust libraries: fast to
  compile, easy to test, reusable (for example, the GDScript engine could be shared with other
  projects).
- **Tool UI crates depend on `jt-tool-api` and their engine**, never on `jt-app`, `jt-db` or
  another tool. Everything a tool needs from the platform (current user, access check, saving
  an activity record, reading class settings) goes through `jt-tool-api`.
- **`jt-app` knows the list of tools** through a single registry file. That file is the only
  place to edit when a tool is added.
- **Only `jt-db` contains SQL.** Tools that need their own tables add migrations and expose
  their queries through a small repository module in `jt-db` (`jt_db::tools::<tool>`), so SQL
  stays checked and in one place.

## How a tool plugs in

`jt-tool-api` defines what a tool is (simplified):

```rust
/// Static description of a tool, shown in menus and the teacher's access settings.
pub struct ToolManifest {
    pub id: ToolId,                 // stable string id, e.g. "typing"; stored in the database
    pub name: &'static str,         // display name
    pub description: &'static str,
    pub icon: &'static str,         // path to an SVG in the public assets
    pub settings_schema: Option<SettingsSchema>, // per-class options the teacher can change
}

/// Everything the app shell needs from a tool.
pub trait Tool: Send + Sync + 'static {
    fn manifest(&self) -> &'static ToolManifest;

    /// The student-facing page, mounted at `/t/<id>/*`. The tool handles its own sub-routes.
    fn student_view(&self) -> AnyView;

    /// Headline numbers for the teacher's class overview grid (one cell per student).
    fn summarize(&self, records: &[ActivityRecord]) -> ProgressSummary;

    /// Optional detailed statistics page for one class, at /teacher/classes/<id>/t/<tool>.
    fn has_teacher_view(&self) -> bool { false }
    fn teacher_view(&self, class: ClassId) -> AnyView { ().into_any() }
}
```

And the registry in `jt-app`:

```rust
// crates/jt-app/src/tools/registry.rs
pub fn all_tools() -> &'static [&'static dyn Tool] {
    &[&jt_typing::TypingTool, &jt_memory::MemoryTool, /* add new tools here */]
}
```

From the registry the shell builds automatically: the student's tool menu (filtered by class
access), the `/t/<id>` routes, the teacher's per-class access checkboxes and settings forms,
and the progress overview grid. Details and a step-by-step guide: [Adding a tool](adding-a-tool.md).

## Access control

Access is checked **on the server, on every request**, never only by hiding buttons.

1. **Session lookup**: the session cookie holds a random token; its hash is looked up in the
   `sessions` table to find the signed-in user.
2. **Role guard**: every teacher-only server function starts with `require_teacher()?`.
3. **Tool guard**: every tool server function starts with `require_tool_access(TOOL_ID)?`,
   which allows a teacher, or a student who belongs to at least one class where the tool is
   enabled.
4. **Page guard**: an Axum middleware (`jt-server/src/routes.rs`) checks every page request
   *before* rendering: anonymous → `/login`, password to change → `/password`, student on
   `/teacher…` or on a tool they cannot use → `/`. Pages themselves therefore never redirect,
   which keeps server rendering and hydration identical. The decision is a pure function,
   `page_decision`, unit-tested on its own. It only shapes navigation: server functions still
   check permissions themselves.
5. **Ownership**: a student can only read and write their own records; a teacher only sees
   classes they own (relevant once there are several teachers).

These checks are small functions in `jt-core::permissions` and `jt-services` with an exhaustive permission
test matrix (see [Testing](testing.md)).

## Progress and statistics

Tools record what students do in two complementary ways:

- **Activity records** (generic, every tool): an append-only table of events
  `(user, tool, kind, payload JSON, score, duration, time)`. The payload is a typed Rust struct
  serialized with serde, with a schema version so it can evolve. This is enough for most
  statistics and needs no new table.
- **Tool tables** (only when needed): relational state such as a student's saved circuits or
  unlocked lessons, created by migrations named after the tool.

The teacher dashboard asks each tool to `summarize` records into a common `ProgressSummary`
(last activity, completion percentage, one headline metric with a label such as "32 WPM"), so
the class overview works the same way for every tool. Tools can add a detailed `teacher_view`
(`has_teacher_view() -> true`): the grid then links to `/teacher/classes/<id>/t/<tool>`, and
the tool reads its data with `jt_tool_api::server::class_records` (teacher who owns the class
only). Dactylo's class statistics are the first example.

## Front-end structure

- Routing with `leptos_router`. Main areas: `/login`, `/` (student home: tool tiles),
  `/t/<tool>/…` (tools), `/teacher/…` (dashboard, classes, students, tool access, statistics).
- Styling: plain CSS with custom properties (one theme file), no CSS framework, assets served
  by the app itself (no third-party CDN, see [privacy](security-privacy.md)).
- Canvas-heavy tools (circuits, some memory games) use SVG first, `<canvas>` via `web-sys`
  only if performance requires it.
- Route-level code splitting (Leptos lazy routes) keeps the first page light: a student who
  only types does not download the GDScript interpreter.
- UI text goes through typed translation structs (`jt-app/src/i18n`) from day one: French by
  default, English through a switch in the header (stored in a cookie). A missing translation
  is a compile error. Tools define their own translation structs the same way.

### The resource rule (hydration)

The server renders a page, the browser then *hydrates* it: it re-runs the same components and
attaches to the existing HTML. Both sides must create the same resources in the same order.
So:

- **Create every `Resource` at the top level of a page component**, never inside `Suspense`
  or `Transition` children, `move ||` closures or `Show` branches (the server may run those
  twice; the ids then no longer match and hydration panics with "expected marker node").
- Pass resources down as props; read them inside `Suspense`/`Transition`.
- Never redirect from a page component; the page guard does it on the server.

## Configuration

Configuration comes from environment variables (12-factor style), loaded into one typed
`Config` struct at startup (`jt-server/src/config.rs`), failing fast with a clear message:
`JT_ENV` (`local`/`dev`/`staging`/`production`), `DATABASE_URL`, `JT_PUBLIC_URL` (must be
https in production; decides whether cookies are `Secure`), `JT_SESSION_HOURS`,
`JT_LOG_FORMAT`, `RUST_LOG`, plus Leptos' own `LEPTOS_SITE_ADDR`. There is no signing secret:
session tokens are random and stored hashed. `.env.example` and `deploy/env/*.env.example`
document them.

## Logging and errors

- `tracing` for structured logs (JSON in production, pretty in development), with a request
  id per HTTP request.
- `thiserror` for typed errors in libraries; one `AppError` type at the server boundary that
  maps to HTTP status codes and to user-friendly messages without leaking internals.
- A `/health` endpoint (checks the database) used by Docker and the deploy job.
