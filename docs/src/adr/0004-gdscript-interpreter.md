# 0004 A GDScript-subset interpreter in Rust

- Status: Accepted
- Date: 2026-12-20

## Context

The GDScript tutorial must run student code instantly, show friendly errors, drive visual
exercises and check answers automatically.

Options:

1. **Godot web export** embedded in the page: real GDScript, but tens of MB to download,
   requires cross-origin isolation headers, slow start, hard to integrate checks and custom
   error messages.
2. **Run code on the server** with headless Godot: needs strong sandboxing of untrusted code,
   more server resources, latency on every run.
3. **Own interpreter for the taught subset**, in Rust, compiled to WASM.

## Decision

Option 3: a lexer/parser/tree-walking interpreter in `jt-gdscript-engine` for the subset of
GDScript the course teaches, with an instruction budget, a host API for visual exercises and
spans for precise error messages.

## Consequences

- Small download, instant execution, full control over error messages and checks, testable
  in plain Rust, no server-side sandbox.
- It is the largest engine to write; scope grows lesson by lesson, not upfront.
- Risk of differences from real Godot: mitigated by a corpus of programs whose expected output
  was produced with real Godot, run in CI.
- The existing mini interpreter in the Stoa project is a starting point; a shared crate is
  possible.

## Update (2026-12-22)

- The interpreter was written from scratch in `jt-gdscript-engine` (lexer, parser,
  analyzer, interpreter). Stoa's mini interpreter is line-based and was only used as a
  reference for Godot's printing and arithmetic rules; no crate is shared between the
  projects, which keeps this repository self-contained.
- The corpus of programs checked against real Godot is not written yet; until then,
  fidelity rests on unit tests that encode Godot 4's documented behaviour.
