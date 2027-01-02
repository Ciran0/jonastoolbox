# Technology choices

Guiding rule: **Rust wherever a mature Rust option exists**; a non-Rust tool only where it is
clearly the better choice and stays outside the application code (reverse proxy, CI runner,
browser test runner). `Cargo.lock` pins exact versions; Dependabot proposes updates.

## Application

| Concern | Choice | Why | Alternatives considered |
|---|---|---|---|
| Language | Rust (stable, edition 2024) | Requirement; one language front and back | — |
| Web framework (UI) | **Leptos** (SSR + hydration) | Most mature full-stack Rust framework; fine-grained reactivity; server functions remove hand-written API glue; good SSR story | Dioxus fullstack (younger fullstack story), Yew (client-only, less active), HTMX + templates (less suited to the interactive tools) |
| HTTP server | **Axum** (Tokio, Tower) | Leptos' first-class integration; huge ecosystem of Tower middleware | Actix Web |
| Build tool | **cargo-leptos** | Builds server + WASM + CSS together, hot reload in dev | Trunk (client-only) |
| Database | **SQLite** (WAL mode) | One file, zero administration, more than fast enough for a few hundred students, trivial backups | PostgreSQL (more to operate; easy to move to later, see [ADR 0002](adr/0002-sqlite.md)) |
| DB access | **SQLx** (runtime queries + `FromRow`) | Async, plain SQL, embedded migrations. Queries are checked by integration tests against a real SQLite database instead of the compile-time macros, which would need a database or committed query metadata at every build | SeaORM, Diesel |
| Sessions | Own `sessions` table (`jt-db`, `jt-services::auth`) | Random token in an HttpOnly cookie, only its SHA-256 hash stored; easy to revoke all sessions of one user (password reset) | tower-sessions (no per-user revocation), JWT (hard to revoke) |
| Password hashing | **argon2** (Argon2id) | Current OWASP recommendation | bcrypt |
| Rate limiting | Small login throttle in `jt-core` (failures per username and per IP in a time window) | Only the login needs it; pure logic, unit-tested | tower_governor (route-level, awkward for one server function) |
| Serialization | **serde** / serde_json; lessons and levels are Rust constants, checked by tests | Standard | — |
| Errors | **thiserror** (libs), one `AppError` at the boundary | Typed, explicit | anyhow everywhere (loses structure) |
| Logging | **tracing** + tracing-subscriber | Structured, async-aware | log |
| i18n | Typed translation structs in Rust (`jt-app/src/i18n`) | One struct field per message; the French and English values are `const`s, so a missing translation is a compile error. No macros, no runtime files. French default, English via a switch stored in a cookie | leptos_i18n (more machinery than needed for two languages), fluent-rs |
| Time | **time** crate | Well-maintained, serde support | chrono |
| Login cards | Print-optimized HTML page (`@media print`) | No extra dependency; the browser prints or saves as PDF | Typst as a library (heavier; possible later for richer reports) |
| Layout of students' pages (HTML and CSS tool) | **taffy** | Flex, grid and blocks computed in Rust, the same in the browser and on the server ([ADR 0008](adr/0008-css-renderer.md)) | Headless Chromium on the server |
| Charts (teacher stats) | Hand-written SVG components | No JS dependency, small | charming / plotters (evaluate later) |

## Quality and tooling

| Concern | Choice |
|---|---|
| Formatting | rustfmt (`cargo fmt`) |
| Linting | clippy with `-D warnings`; workspace-level `[lints]` (e.g. `missing_docs = "warn"`, `unsafe_code = "forbid"`) |
| Test runner | **cargo-nextest** (faster, clearer output) + `cargo test --doc` for doctests |
| Property tests | **proptest** (engines: typing, memory, circuits) |
| End-to-end tests (planned) | **Playwright** (TypeScript). *Deliberate exception*: Rust WebDriver crates (thirtyfour, fantoccini) work but are far less ergonomic for this. Kept to a handful of critical flows. |
| Coverage | **cargo-llvm-cov** |
| Supply chain | **cargo-deny** (licences, advisories, duplicate versions) |
| Dev automation | **xtask** pattern (`cargo xtask …`, plain Rust instead of shell scripts) |
| Docs | rustdoc (API), **mdBook** (this book), ADRs in Markdown |
| Changelog | **git-cliff** (Rust) from Conventional Commits |

## Delivery and hosting

| Concern | Choice | Why |
|---|---|---|
| Version control | Git, GitHub (account `Ciran0`) | Requirement |
| CI/CD | **GitHub Actions** on Linux runners | Integrated with GitHub; Linux minutes are the cheapest |
| Artifact | **Docker image** in GitHub Container Registry (ghcr.io) | Reproducible; same image in staging and production |
| Server | **Hetzner Cloud VPS** (Germany/Finland), Ubuntu LTS | EU data location (GDPR), cheap, reliable |
| Reverse proxy / TLS | **Caddy** | Automatic Let's Encrypt certificates, three-line config |
| Backups | SQLite `VACUUM INTO` + **rustic** (Rust port of restic) to an EU storage box | Encrypted, deduplicated, restorable |

Docker is only needed on the server and in CI. Local development runs natively with
`cargo leptos watch` (no Docker on the development PC).

See [Hosting and operations](hosting.md) and [CI/CD](ci-cd.md) for the details.
