# 0003 Tools as crates behind one trait, compile-time registry

- Status: Accepted
- Date: 2026-12-20

## Context

Adding tools and working on one tool must be easy and must not risk breaking the platform or
other tools.

## Decision

- Each tool is two crates: a pure **engine** and a **UI** crate.
- The UI crate implements the `Tool` trait from `jt-tool-api` (manifest, student view,
  progress summary, optional teacher view).
- Tools are listed in one registry file in `jt-app`; the shell derives menus, routes, access
  settings and dashboards from it.
- Tools never depend on each other, on `jt-app` or on `jt-db` directly.
- Progress is stored as typed, versioned activity records in a shared table; tool tables only
  when necessary.

Rejected: runtime plugins (dynamic libraries or WASM modules loaded at runtime). They add
complexity (ABI, sandboxing, loading) with no benefit for a single deployment where every tool
is compiled in.

## Consequences

- A tool is developed and tested in isolation (`cargo nextest run -p jt-<tool>-engine`).
- Compile-time checking across the whole app; removing a tool is deleting a line and a folder.
- Every tool ships in the same binary; code splitting keeps the browser download per tool.
- The `Tool` trait is a central contract: changing it touches every tool, so it is kept small.
