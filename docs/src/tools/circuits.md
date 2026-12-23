# Circuit simulator

Students wire logic gates on a board, level after level: from a single NAND gate to the other
gates, then selection, binary arithmetic and memory. It belongs to the genre of *Turing
Complete* and *NandGame*; the levels, texts, drawings and code are original to this project.

**Tool id:** `circuits` · **Crates:** `jt-circuits-engine`, `jt-circuits`

## The levels

Four chapters, 24 levels. A level offers the parts unlocked by the levels before it.

| # | Id | The circuit | Unlocks | Size for the star (NAND) |
|---|---|---|---|---|
| **Logic gates** | | | | |
| 1 | `wire` | A lamp follows a switch | NAND | 0 |
| 2 | `nand` | Off only when both are on | | 1 |
| 3 | `not` | The opposite | NOT | 1 |
| 4 | `and` | Both | AND | 2 |
| 5 | `or` | At least one | OR | 3 |
| 6 | `nor` | Neither | NOR | 4 |
| 7 | `xor` | Different (staircase light) | XOR | 4 |
| 8 | `xnor` | Equal | XNOR | 5 |
| **Choosing and comparing** | | | | |
| 9 | `alarm` | Armed, and door or window open | | 3 |
| 10 | `majority` | At least two votes out of three | | 6 |
| 11 | `mux` | A or B, chosen by S | Selector | 4 |
| 12 | `demux` | One signal to one of two lamps | | 4 |
| 13 | `equal2` | Two 2-bit numbers are equal | | 12 |
| 14 | `decoder` | One lamp out of four | | 10 |
| **Computing in binary** | | | | |
| 15 | `half-adder` | Adds 2 bits | Half adder | 5 |
| 16 | `full-adder` | Adds 3 bits | Full adder | 9 |
| 17 | `adder4` | Adds two 4-bit numbers | | 32 |
| 18 | `negate` | Two's complement, 4 bits | | 18 |
| 19 | `add-subtract` | A + B or A − B, 4 bits | | 51 |
| **Remembering** | | | | |
| 20 | `sr-latch` | Set / reset, with a loop | | 4 |
| 21 | `latch` | One-bit memory cell | D latch | 4 |
| 22 | `flip-flop` | Copies D when the clock turns on | D flip-flop | 9 |
| 23 | `toggle` | Changes at every press | | 10 |
| 24 | `counter` | Counts 0 to 3 | | 20 |

The **star** goes to a design as small as the reference solution. Sizes are counted in NAND
gates (a NOT is worth 1, a XOR 4, a full adder 9…), so using a ready-made part is never
cheaper than what it contains.

## Student view

- **Level list** by chapter, with ✓ solved, ★ star and 🔒 locked levels.
- **A level**: the goal, an explanation, hints on demand, the board and the table of tests.
  Clicking a row of the table puts the circuit in that situation, which is how to find out
  why it fails.
- **The board**: click a part to add it, drag it to move it, drag between two pins (or click
  one, then the other) to draw a wire, pull on a connected input to unplug it, click a switch
  to flip it. Signals are live. Undo/redo, delete, automatic tidying, zoom. Keyboard: Delete,
  Ctrl+Z / Ctrl+Y, Escape, arrow keys to nudge the selected part. Touch uses the same
  gestures. The board is meant for a computer or a tablet; on a phone it fits, but must be
  zoomed to be usable.
- **Check** sends the design to the server. The latest checked design comes back at the next
  visit; work that was never checked is lost when the page is closed.
- **Sandbox**: an empty board with switches, lamps and every part unlocked so far. Up to 20
  designs can be saved by name.

Drawing wires needs a pointer: there is no keyboard-only way to build a circuit yet.

## Teacher view

- **Class settings**: how many levels are open; free order, or one after the other (default);
  hints; sandbox.
- **Progress table**, students × levels: ✓, ★, or the number of failed checks.
- **Difficult levels**: where most students tried without succeeding.
- **A student's designs**: the latest design of each level and the sandbox designs, on a
  read-only board whose switches work.
- **Reference solutions**, to demonstrate on the class screen.

Teachers trying the student view have every level and part open.

## Engine (`jt-circuits-engine`)

| Module | Role |
|---|---|
| `part` | The kinds of parts and what they compute |
| `circuit` | A design: parts and wires (output pin → input pin, one wire per input); validation |
| `sim` | The simulator |
| `geometry` | Positions of pins and wires, and what is under the pointer |
| `netlist` | Circuits as short texts (`m = nand A B; Q <- m`), used for the reference solutions; automatic placement |
| `levels` | The course |
| `check` | Grading a design against a level |

**Simulation.** Each part takes one *round* to react to its inputs, and rounds repeat until
nothing changes. Loops therefore work, and memory can be built from gates. In a perfectly
symmetrical loop, both sides could flip together forever; a real circuit always has a faster
side, so when rounds do not settle, parts are updated one after the other. If that does not
settle either, the circuit oscillates, and the student is told so.

**Power-up.** Signals settling when the circuit starts (or when a wire is plugged in) are not
clock ticks: flip-flops start off.

**Tests** are of two kinds:

- *Table*: every combination of the switches, up to 512. Each row starts from a freshly
  powered circuit. Above 16 rows, only the first 8 failures are shown.
- *Steps*: played in order on the same circuit, for memory. One switch changes per step, so
  the result never depends on which of two signals arrives first.

Unit tests check that every reference solves its level with the parts offered, that each part
behaves like the circuit that unlocked it and is worth as many NANDs, and that common
alternative solutions are accepted. A property test runs random circuits.

## Server functions and trust

| Function | Who | What it does |
|---|---|---|
| `my_overview` | tool access | Settings, progress and designs of the signed-in user |
| `submit_design` | tool access | Refuses locked levels; validates the design (at most 200 parts, only the parts offered, the level's switches and lamps unchanged); simulates it and records the result |
| `save_design` | tool access, sandbox open | Saves or deletes a sandbox design |
| `class_overview`, `load_student_work`, `save_circuit_settings` | teacher who owns the class | The teacher view |

The browser sends only the design, never a verdict. The reference solutions are part of the
program that browsers download; the student view does not show them.

## Recorded activity

- `level_checked` V1 `{ level, solved, nands, circuit }`, one per check.
- `design_saved` V1 `{ name, circuit }`; the latest one for a name wins, and `circuit: null`
  deletes it.

Sandbox designs are activity records rather than a table of their own: no migration, and
exporting or deleting a student covers them automatically. Deleting a design hides it; its
earlier records go when the student is deleted.

## Ideas for later

- A clock that ticks by itself, buses, registers, a small processor.
- Turning one's own design into a reusable part.
- Selecting and moving several parts at once; building with the keyboard only.
