# GDScript tutorial

An interactive course that teaches programming with GDScript (the language of the Godot game
engine) from zero, in the spirit of GDQuest's *Learn GDScript From Zero*: short explanations
with runnable examples, then exercises the student solves by writing code that runs
immediately in the browser and is checked automatically.

**Tool id:** `gdscript` · **Crates:** `jt-gdscript-engine` (`tools/gdscript/engine`),
`jt-gdscript` (`tools/gdscript/ui`)

All lesson texts, examples and exercises are original to this project; only the general
progression (print → calling functions → variables → … → static types → `match` → vectors) follows the usual
path of such courses.

## The course

16 lessons, 35 exercises, in French and English (`tools/gdscript/engine/src/course.rs`):

| # | Lesson (id) | Teaches | Exercises |
|---|---|---|---|
| 1 | `first-program` | `_ready()`, `print()`, indentation | `hello`, `two-lines` |
| 2 | `calling-functions` | calling functions with arguments; the turtle | `square`, `stairs` |
| 3 | `variables` | `var`, assignment, reading error messages | `lives`, `fix-name` |
| 4 | `types` | `int`, `float`, `String`, `bool`, `str()`, integer division | `score-text`, `average` |
| 5 | `operators` | `+ - * / %`, `+=` and friends | `ouch`, `share-candies` |
| 6 | `own-functions` | `func`, `pass` | `cheer`, `two-squares` |
| 7 | `parameters-return` | parameters, `return` | `square-number`, `full-name`, `rectangle` |
| 8 | `conditions` | `if`/`elif`/`else`, comparisons | `describe-number`, `grade` |
| 9 | `logic` | `and`, `or`, `not` | `can-ride`, `weekend` |
| 10 | `while-loops` | `while` | `countdown`, `doubling` |
| 11 | `for-loops` | `for`, `range()` | `sum-100`, `hexagon`, `times-table` |
| 12 | `arrays` | arrays, indices, `append()`, `size()` | `array-total`, `array-biggest`, `array-evens` |
| 13 | `dictionaries` | dictionaries, `has()`, iterating keys | `count-items`, `add-item` |
| 14 | `static-types` | `: int`, `:=`, typed functions | `fix-type`, `typed-average` |
| 15 | `match` | `match`, several values per pattern, `_` | `weapon-damage`, `season` |
| 16 | `vectors` | `Vector2`, `.x`/`.y`, vector arithmetic, `length()`, `distance_to()` | `position-after`, `in-range` |

Lesson and exercise ids are stored in activity records: **never rename one**; add new ones.

Each exercise has a goal, starter code, a solution, hints and **checks**:

| Check | Passes when |
|---|---|
| `Output(lines)` | the program prints exactly these lines (trailing spaces ignored) |
| `Returns { call, expected }` | evaluating `call` (e.g. `square(3)`) gives `expected` (a GDScript literal); an `int` never matches an expected `String`, but matches an expected `float` |
| `Drawing` | the turtle draws the same picture as the solution (order, direction and splitting of the lines do not matter) |
| `Uses(construct)` | the code uses a `for`/`while`/`if`/`match`, defines a function, or calls a function or method |

Tests in `course.rs` guarantee that every solution passes, every starter code fails, every
example runs without error and every text exists in both languages.

**Visual exercises** use a turtle: `move_forward(d)`, `turn_right(deg)`, `turn_left(deg)`
and `jump(x, y)`. It starts at (0, 0) facing right; as in Godot, *y* grows downward. The
solution's drawing is shown faintly underneath the student's, as a model.

## Student view

`/t/gdscript`: the list of lessons with exercises passed per lesson and a "continue here"
mark; locked lessons show a padlock. A lesson page shows the explanations, examples with a
**Run** button, then each exercise with:

- a code editor (line numbers, syntax colours, Tab inserts a tab, Enter keeps the
  indentation and adds a level after `:`);
- **Run**: runs the code in the browser — console, error message pointing at the line
  (the line is highlighted), turtle drawing;
- **Check**: sends the code to the server, which runs the checks and saves the attempt; the
  list of checks turns green or red;
- hints, revealed one at a time (if the class allows them);
- the solution, once passed or after the number of failed checks the teacher chose.

The student's latest code for each exercise is restored when they come back.

## Teacher view

`/teacher/classes/<class>/t/gdscript`:

- **Settings** of the class: lessons open (all, or up to lesson *N*), whether hints may be
  shown, after how many failed checks the solution appears (0: never).
- **Progress table**: one row per student, one column per lesson (exercises passed / total,
  green when complete, yellow when started), total, number of checks and last activity.
- **Hard exercises**: the five exercises where most active students are stuck (tried,
  not passed), with their failed checks.
- **Student detail** (click a row): every exercise with its status and number of checks, and
  the student's latest code.

## Engine: a GDScript-subset interpreter in Rust

Running real Godot in the browser is heavy and hard to inspect, so the engine is an
interpreter for the subset of GDScript the course teaches
(see [ADR 0004](../adr/0004-gdscript-interpreter.md)). Pipeline:

1. `lexer`: tokens with spans (line, column); indentation becomes INDENT/DEDENT tokens;
   mixed tabs and spaces, bad dedents, unterminated strings are errors. Newlines inside
   brackets and after `\` are ignored.
2. `parser`: recursive descent with GDScript 4 precedence (`**` binds tighter than unary
   minus, `not` looser than comparisons, `x if c else y`). Top level: `extends`,
   `class_name`, `var`, `const`, `func`. Statements: `var`/`const` (with `: Type` or `:=`),
   assignment and `+= -= *= /= %=`, `if`/`elif`/`else`, `while`, `for`, `match` (values,
   several values, `_`), `break`, `continue`, `pass`, `return`. One-line blocks after `:`.
3. `analyze`: before running, like Godot's analyzer — undeclared names and unknown functions
   (with "did you mean …?" suggestions), wrong number of arguments, duplicate declarations,
   assignment to a constant, `break`/`continue` outside a loop, a function used without `()`.
4. `interp`: a tree-walking interpreter. Members are initialized in order, then `_ready()`
   runs. Typed variables convert on assignment as Godot does (`int` ← 2.7 stores 2) and
   refuse other types. Arrays and dictionaries are shared references, like in Godot.
5. `builtins`: `print`, `prints`, `printt`, `str`, `int`, `float`, `bool`, `len`, `range`,
   math (`abs`, `sign`, `min`, `max`, `clamp`, `sqrt`, `pow`, `floor`, `ceil`, `round`,
   `posmod`, `lerp`), random numbers (`randi`, `randf`, `randi_range`, `randf_range`, seeded
   so runs are reproducible), `Vector2`, `typeof`, constants `PI`, `TAU`, `INF`, `NAN`;
   methods of `String`, `Array`, `Dictionary` and `Vector2`; `%` string formatting.
   Values print as Godot 4 prints them (`2.0`, `[1, "a"]`, `{ "hp": 3 }`, `<null>`).
6. `turtle`: the host providing the drawing functions (a `Host` trait, so other visual
   hosts can be added).
7. `checks`: `run_program` and `check_exercise`, used by both the browser and the server.

<a id="limits"></a>**Limits.** Submitted programs also run on the server, so everything is bounded; past a
limit, the program stops with a clear message ("is there a loop that never ends?"):

| Limit | Value |
|---|---|
| Steps (statements, loop turns, calls) | 300,000 |
| Data handled (`meter.rs`: bytes and elements created, copied or searched) | ≈ 64 MB |
| Nested calls | 200 |
| Nested arrays and dictionaries when printing, comparing, copying | 50 levels |
| One statement | 500 operators, 60 levels of brackets |
| Output | 500 lines of 5,000 characters, 5,000 drawn lines |

A new operation whose cost depends on the size of its values must charge it to `meter` first
(see `builtins::spend`); add a case to `engine/tests/hostile.rs`. On the server, programs run
on their own thread, at most four at once and one per student (`jt_tool_api::server::run_heavy`).

**Errors** carry a line and a beginner-friendly message in French or English, e.g.
*Ligne 3 : « enrgy » n'est pas déclaré. Voulais-tu dire « energy » ?*

**Not supported (yet):** classes, inner classes, signals, `await`, nodes and scenes, lambdas,
`enum`, string formatting beyond `%s %d %f`. The parser reports them as syntax errors.

## Server functions and trust

| Function | Guard | Does |
|---|---|---|
| `my_overview()` | tool access | class settings (validated) and the student's progress |
| `submit_exercise(exercise, code)` | tool access; lesson open (teachers exempt); code ≤ 10 KB | runs the checks **on the server**, saves the attempt, returns the report |
| `class_overview(class)` | teacher owns the class | settings and every student's progress |
| `save_settings(class, settings)` | teacher owns the class | validates and saves |

The browser's own verdict is never trusted: only the server's run is recorded. Solutions are
compiled into the page (the browser draws the model and the server checks against it), so a
determined student could dig them out of the site's code; the tutorial accepts this.

## Recorded activity

`exercise_checked` V1 `{ exercise, passed, code }` (score 1.0 or 0.0), one record per
**Check** click. Progress (passed, number of checks, failures before the first success,
latest code) is computed from these records (`ui/src/progress.rs`).

## Ideas for later

- A corpus of programs whose output was produced with real Godot, run in CI.
- More lessons: classes and signals, a mini-game project.
- Visual hosts beyond the turtle (a robot on a grid, sprites).
- Exercises written by the teacher.
