# Testing strategy

Most of the value is in testing the **engines** (pure logic) and the **permissions** (who can
do what). The UI gets a thin layer of end-to-end tests on critical flows.

```text
          ▲  few      End-to-end (Playwright): login, teacher creates class,
          │           student opens an enabled tool and cannot open a disabled one
          │
          │           Server integration tests: server functions against an in-memory
          │           SQLite database; full permission matrix
          │
          ▼  many     Unit + property + snapshot tests: jt-core rules, every engine
```

## Layers

| Layer | What | How |
|---|---|---|
| Unit | `jt-core` rules, engine functions | `#[cfg(test)] mod tests` next to the code |
| Property | Engine invariants (typing stats, staircase, circuit simulation, interpreter) | proptest |
| Snapshot | Parser ASTs, interpreter error messages, summaries | insta (`cargo insta review`) |
| Doc | Examples in doc comments compile and run | `cargo test --doc` |
| Integration | Server functions + DB + sessions, migrations apply cleanly | `crates/jt-server/tests/`, fresh in-memory SQLite per test |
| Permission matrix | For each server function × role (anonymous, student without access, student with access, other teacher, owner teacher): expected allow/deny | table-driven integration test; a check fails CI if a server function is missing from the table |
| Browser | Code that only runs in WASM | wasm-bindgen-test, sparingly |
| End-to-end | A handful of user journeys in a real browser | Playwright against a locally started server with a seeded database |

## Conventions

- A bug fix starts with a failing test that reproduces it.
- Tests are deterministic: engines take a seed for randomness and a clock for time.
- Test data builders (`TestApp::new().with_class("2B").with_student("lea")…`) keep integration
  tests short and readable.
- Coverage is measured with cargo-llvm-cov and shown in CI; there is no hard threshold at first,
  but engines are expected to stay well covered.

## Running

```sh
cargo xtask ci          # what CI runs: fmt check, clippy, nextest, doctests, cargo-deny
cargo nextest run       # all Rust tests
cargo nextest run -p jt-typing-engine   # one crate
cd e2e && npx playwright test           # end-to-end (needs the server running)
```
