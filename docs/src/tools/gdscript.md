# GDScript tutorial

An interactive course that teaches programming with GDScript (Godot's language) from zero,
in the spirit of *Learn GDScript From Zero*: short explanations, then exercises the student
solves by writing code that runs immediately in the browser.

**Tool id:** `gdscript` · **Crates:** `jt-gdscript-engine`, `jt-gdscript`

## Scope (first version)

- Lessons written in Markdown with embedded runnable examples (`content/gdscript/`).
- Exercises with a starter code, instructions, hints and automatic checks.
- A code editor with syntax highlighting and line numbers.
- Visual exercises: a small 2D scene (a robot/turtle on a grid, shapes to draw) that the code
  controls, so results are seen, not only printed.
- Friendly error messages in the UI language, pointing to the line.

All lesson content and visuals are written for this project.

## Engine: a GDScript-subset interpreter in Rust

Running real Godot in the browser is heavy (tens of MB, special headers) and hard to inspect,
so the engine is an interpreter for the **subset of GDScript the course teaches**
(see [ADR 0004](../adr/0004-gdscript-interpreter.md)):

1. **Lexer** with indentation tokens (INDENT/DEDENT), like Python.
2. **Parser** producing an AST, with precise spans for error messages.
3. **Tree-walking interpreter**: variables and type hints, `int/float/bool/String`, arrays,
   dictionaries, `if/elif/else`, `for`, `while`, `match`, functions, `return`, built-ins
   (`print`, `range`, `len`, `str`, math). Later: classes, signals, `Vector2`.
4. **Host API**: functions provided by the exercise (e.g. `move_forward()`, `turn_left()`,
   `draw_circle()`) so the same interpreter drives every visual exercise.
5. **Safety**: an instruction budget and recursion limit, so an infinite loop stops with a
   clear message instead of freezing the tab.

A mini GDScript interpreter already exists in the Stoa project (`stoa-core/answers`); it is a
starting point and could become a shared crate used by both projects.

### Checks

Each exercise declares checks in TOML: expected printed output, values of variables, return
values of functions for given inputs, or final state of the visual scene. Checks run in the
browser for instant feedback and again on the server when the result is saved.

Testing: snapshot tests (insta) for the parser and error messages, and a corpus of small
GDScript programs with their expected output (verified once against real Godot) to keep the
interpreter faithful.

## Recorded activity

`exercise_attempted { exercise_id, passed, attempts, code }` (the student's final code is
kept so the teacher can read it).

## Teacher view

Progress through lessons per student, exercises where many students struggle (most
attempts), and each student's submitted code.
