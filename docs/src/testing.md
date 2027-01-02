# Testing strategy

Most of the value is in testing the **engines** (pure logic) and the **permissions** (who can
do what). The UI gets a thin layer of end-to-end tests on critical flows.

```text
          ▲  few      End-to-end in a real browser: by hand for now (Playwright planned)
          │
          │           Server integration tests: server functions against an in-memory
          │           SQLite database; full permission matrix
          │
          ▼  many     Unit + property tests: jt-core rules, every engine
```

## Layers

| Layer | What | How |
|---|---|---|
| Unit | `jt-core` rules, engine functions | `#[cfg(test)] mod tests` next to the code |
| Property | Engine invariants (typing, memory, circuits) | proptest |
| Course content | Every lesson, exercise and level can be solved: reference solutions pass, starting code does not | engine tests |
| Hostile input | Student programs that try to exhaust time, memory or stack | `tests/hostile.rs` of the `gdscript` and `css` engines |
| Database | Every query, against a fresh in-memory SQLite; migrations apply cleanly | tests in each `jt-db` module |
| Services | Login, sessions, throttling, accounts | `crates/jt-services/tests/auth_flow.rs` |
| Permission matrix | Service function × kind of user: expected allow/deny. **Add a row for each new function** | `crates/jt-services/tests/permissions.rs` |
| HTTP | Router: headers, CSP, CSRF, size limit, cookies, page guard | `crates/jt-server/tests/http.rs` |
| Doc | Examples in doc comments compile and run | `cargo test --doc` |

**Not there yet:** automated end-to-end tests (`e2e/` is empty). Until then, a change to pages
is clicked through locally as teacher and as student before the pull request.

## Conventions

- A bug fix starts with a failing test that reproduces it.
- Tests are deterministic: engines take a seed for randomness and a clock for time.
- `jt-services/tests/common` builds a small world (two teachers, their classes and students)
  shared by the integration tests.
- Coverage is measured with cargo-llvm-cov and shown in CI; there is no hard threshold at first,
  but engines are expected to stay well covered.

## Running

```sh
cargo xtask ci          # what CI runs: format, clippy (server and browser), tests, docs, cargo-deny
cargo test --workspace  # all Rust tests (or `cargo nextest run`, faster)
cargo test -p jt-typing-engine   # one crate
```
