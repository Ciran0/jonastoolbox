# 0001 Full-stack Rust with Leptos and Axum

- Status: Accepted
- Date: 2026-12-20

## Context

The app must be written in Rust as much as possible, be maintained by one person, and host
highly interactive tools (typing, games, circuit editor, code editor) next to ordinary pages
(login, dashboards, forms).

## Decision

Use **Leptos** with server-side rendering and hydration, served by **Axum**, built with
**cargo-leptos**. Interactive logic runs in the browser as WebAssembly; data access runs in
server functions.

## Consequences

- One language and one type system from database to browser; shared types between client and
  server without a separate API definition.
- Engines written as plain Rust libraries run in the browser *and* on the server (to re-check
  results).
- Every UI crate must forward the `ssr` / `hydrate` features; this is boilerplate that the
  `new-tool` xtask generates.
- Leptos evolves quickly and has breaking releases; pin versions and upgrade deliberately, one
  dedicated PR at a time.
- WASM bundle size must be watched; route-level code splitting is part of the design.
