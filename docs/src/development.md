# Development workflow and conventions

## Prerequisites

- Rust stable via rustup, with the WASM target: `rustup target add wasm32-unknown-unknown`
- `cargo install cargo-leptos cargo-nextest cargo-deny mdbook sqlx-cli` (or `cargo binstall …`)
- Node.js only for the end-to-end tests in `e2e/`

## Daily loop

```sh
cargo leptos watch      # run the app with hot reload
cargo nextest run       # tests
cargo xtask ci          # everything CI checks, before pushing
```

## Code conventions

- **Organization**: one responsibility per crate (see [Architecture](architecture.md)); inside a
  crate, one module per concept; files stay short enough to read in one sitting.
- **Comments**: every public item has a `///` doc comment saying what it is for (enforced by
  the `missing_docs` lint on library crates); each crate and module starts with a `//!` comment
  explaining its role. Inside functions, comments explain *why*, not *what*.
- **Errors**: no `unwrap()`/`expect()` in non-test code except where an invariant makes failure
  impossible, with a comment saying why.
- **No `unsafe`** (`unsafe_code = "forbid"` at workspace level).
- **Language**: code, identifiers and technical documentation in English; user interface in
  French by default through i18n keys.
- **Formatting and lints**: `cargo fmt` and clippy clean; CI rejects warnings.

## Documentation rules

- Behaviour change → update the relevant book page in the same pull request.
- Significant technical decision → new ADR in `docs/src/adr/` (copy the template).
- New tool → new page in `docs/src/tools/`.

## Working with Claude Code

`CLAUDE.md` at the repository root summarizes these conventions for AI-assisted sessions.
