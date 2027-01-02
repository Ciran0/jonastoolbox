# JonasToolbox

A web app that gathers the tools I use to teach secondary school students in one place.
Students sign in with an account I create for them and see only the tools their class is
allowed to use. I manage classes, accounts and tool access, and follow each student's
progress.

Status: the platform and the five tools below are written and run on staging; production is
not open yet. See the [roadmap](docs/src/roadmap.md) for what comes next.

## Tools

| Tool | Similar to | Doc |
|---|---|---|
| Typing practice | TypingClub | [docs/src/tools/typing.md](docs/src/tools/typing.md) |
| Working-memory trainer | n-back, digit span, Corsi blocks, operation span | [docs/src/tools/memory.md](docs/src/tools/memory.md) |
| Interactive GDScript tutorial | Learn GDScript From Zero | [docs/src/tools/gdscript.md](docs/src/tools/gdscript.md) |
| Logic circuit simulator | Turing Complete (the genre, not its content) | [docs/src/tools/circuits.md](docs/src/tools/circuits.md) |
| Anatomy of a computer and of Windows | — | [docs/src/tools/computer.md](docs/src/tools/computer.md) |
| HTML and CSS, with drawings to copy | — | [docs/src/tools/css.md](docs/src/tools/css.md) |

## Stack in one paragraph

Everything is Rust: a single **Axum** server binary renders a **Leptos** app on the server
and hydrates it in the browser as **WebAssembly**. Data lives in **SQLite** through **SQLx**.
Each tool is a pair of crates: a pure-Rust *engine* (the logic, fully unit-tested) and a
*UI* crate that plugs into the app through one trait. The app ships as one Docker image,
built by **GitHub Actions** and deployed to an EU-hosted VPS behind **Caddy** (automatic
HTTPS). Details and reasons: [docs/src/tech-stack.md](docs/src/tech-stack.md).

## Documentation

The documentation is an [mdBook](https://rust-lang.github.io/mdBook/) in [`docs/`](docs/):

- [Architecture](docs/src/architecture.md): crates, request flow, how tools plug in
- [Technology choices](docs/src/tech-stack.md)
- [Data model](docs/src/data-model.md)
- [Accounts, security and privacy (GDPR)](docs/src/security-privacy.md)
- [Adding a tool](docs/src/adding-a-tool.md)
- [Testing strategy](docs/src/testing.md)
- [CI/CD and release process](docs/src/ci-cd.md)
- [Hosting and operations](docs/src/hosting.md)
- [Development workflow and conventions](docs/src/development.md)
- [Architecture decision records](docs/src/adr/README.md)
- [Roadmap](docs/src/roadmap.md)

Read it locally:

```sh
cargo install mdbook
mdbook serve docs --open
```

API documentation is generated from code comments with `cargo doc --workspace --no-deps --open`.

## Licence

All rights reserved, until a licence is chosen (see [open questions](docs/src/roadmap.md#open-questions)).
