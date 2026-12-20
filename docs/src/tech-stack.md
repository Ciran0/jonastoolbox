# Technology choices

Guiding rule: **Rust wherever a mature Rust option exists**; a non-Rust tool only where it is
clearly the better choice and stays outside the application code (reverse proxy, CI runner,
browser test runner). Pin exact versions in `Cargo.toml` when scaffolding (take the latest
stable release at that time) and let Dependabot propose updates.

## Application

| Concern | Choice | Why | Alternatives considered |
|---|---|---|---|
| Language | Rust (stable, edition 2024) | Requirement; one language front and back | — |
| Web framework (UI) | **Leptos** (SSR + hydration) | Most mature full-stack Rust framework; fine-grained reactivity; server functions remove hand-written API glue; good SSR story | Dioxus fullstack (younger fullstack story), Yew (client-only, less active), HTMX + templates (less suited to the interactive tools) |
| HTTP server | **Axum** (Tokio, Tower) | Leptos' first-class integration; huge ecosystem of Tower middleware | Actix Web |
| Build tool | **cargo-leptos** | Builds server + WASM + CSS together, hot reload in dev | Trunk (client-only) |
| Database | **SQLite** (WAL mode) | One file, zero administration, more than fast enough for a few hundred students, trivial backups | PostgreSQL (more to operate; easy to move to later, see [ADR 0002](adr/0002-sqlite.md)) |
| DB access | **SQLx** | Compile-time checked SQL, async, embedded migrations | SeaORM, Diesel |
| Sessions | **tower-sessions** + SQLx store | Server-side sessions, revocable, HttpOnly cookie | JWT (harder to revoke, no benefit here) |
| Password hashing | **argon2** (Argon2id) | Current OWASP recommendation | bcrypt |
| Rate limiting | **tower_governor** | Throttle login attempts | — |
| Serialization | **serde** / serde_json, **toml** for content files | Standard | — |
| Errors | **thiserror** (libs), one `AppError` at the boundary | Typed, explicit | anyhow everywhere (loses structure) |
| Logging | **tracing** + tracing-subscriber | Structured, async-aware | log |
| i18n | **leptos_i18n** | Compile-time checked translation keys | fluent-rs |
| Time | **time** crate | Well-maintained, serde support | chrono |
| Documents (credential sheets, reports) | **Typst** as a library | Pure Rust, already used in other projects; produces PDF login cards for students | printpdf |
| Charts (teacher stats) | Hand-written SVG components | No JS dependency, small | charming / plotters (evaluate later) |

## Quality and tooling

| Concern | Choice |
|---|---|
| Formatting | rustfmt (`cargo fmt`) |
| Linting | clippy with `-D warnings`; workspace-level `[lints]` (e.g. `missing_docs = "warn"`, `unsafe_code = "forbid"`) |
| Test runner | **cargo-nextest** (faster, clearer output) + `cargo test --doc` for doctests |
| Property tests | **proptest** (engines: typing stats, circuit simulation, interpreter) |
| Snapshot tests | **insta** (parser ASTs, error messages, rendered summaries) |
| Browser unit tests | wasm-bindgen-test (a few, for browser-only code) |
| End-to-end tests | **Playwright** (TypeScript). *Deliberate exception*: Rust WebDriver crates (thirtyfour, fantoccini) work but are far less ergonomic for this. Kept to a handful of critical flows. |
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
| Backups | SQLite online backup + **rustic** (Rust port of restic) to EU object storage | Encrypted, deduplicated, restorable |

Docker is only needed on the server and in CI. Local development runs natively with
`cargo leptos watch` (no Docker on the development PC).

See [Hosting and operations](hosting.md) and [CI/CD](ci-cd.md) for the details.
