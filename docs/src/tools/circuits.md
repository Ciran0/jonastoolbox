# Circuit simulator

A logic-circuit sandbox and puzzle progression in the genre of *Turing Complete*: start from a
single gate, build the other gates, then adders, memory and eventually a tiny computer. The
levels, art and progression are designed for this project.

**Tool id:** `circuits` · **Crates:** `jt-circuits-engine`, `jt-circuits`

## Scope (first version)

- A grid editor: place components, draw wires, move/delete/select, undo/redo, zoom/pan.
- Components: inputs (switches), outputs (lamps), NAND (the starting primitive), then gates the
  student has *built* become available as reusable components.
- **Levels**: a goal (e.g. "build XOR"), the parts allowed, and test vectors. The simulator
  runs all vectors and shows which fail.
- Sandbox mode with all unlocked parts and saved designs.
- Later: clocked components (latches, registers), buses, a step-by-step clock, a small CPU
  level series.

## Engine (`jt-circuits-engine`)

Pure Rust, independent from the editor:

- `Circuit`: components, pins and nets (wires merged into nets with union-find).
- **Custom components** are circuits themselves, instantiated hierarchically and flattened for
  simulation.
- **Simulation**: combinational logic evaluated in topological order; circuits with feedback
  (latches) use tick-based, event-driven propagation with oscillation detection.
- `Level`: allowed parts + test vectors; `verify(circuit, level) -> Report`.
- Serialization of designs (serde) for saving and sharing.

Property tests check, for example, that the student-built gates match their truth tables and
that flattening a custom component never changes its behaviour.

## Rendering

SVG through Leptos components first (simple, accessible, easy hit-testing). If very large
designs become slow, switch the board to `<canvas>` via `web-sys` without touching the engine.

## Recorded activity

`level_solved { level_id, component_count, nand_count, ticks }` plus saved designs in
`circuits_saved_designs`.

## Teacher view

Level reached per student, solution sizes (fewer NANDs = more elegant), and the ability to open
a student's design read-only.
