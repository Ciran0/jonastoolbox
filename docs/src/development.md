# Development workflow and conventions

## Prerequisites

- Rust stable via rustup, with the WASM target: `rustup target add wasm32-unknown-unknown`
- `cargo install cargo-leptos cargo-deny mdbook` (or `cargo binstall …`); optional:
  `cargo-nextest` (faster test runs)

## Daily loop

```sh
cargo leptos watch      # run the app with hot reload on http://127.0.0.1:3000
cargo test --workspace  # tests
cargo xtask ci          # everything CI checks, before pushing
cargo xtask tidy        # deletes old builds; `ci` does it by itself above 40 GB
```

## Local data

The local database is `data/dev.sqlite` (git-ignored; created and migrated on first start).

```sh
# demo teacher "prof", class "2e B (démo)" and ten fake students; prints random passwords
cargo run -p jt-server -- seed-demo
# a real teacher account (prints a generated password unless --password is given)
cargo run -p jt-server -- create-teacher --username jonas --name "Jonas G."
# consistent copy of the database
cargo run -p jt-server -- backup data/backup.sqlite
```

Passwords are generated at run time and never written in the repository (it is public).

## Adding a tool

```sh
cargo xtask new-tool typing
```

copies `tools/example`, renames it, registers it in `jt-app` and adds a book page; see
[Adding a tool](adding-a-tool.md).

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
