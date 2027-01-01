# HTML and CSS

Students learn the basics of HTML and CSS with examples they can change, solve exercises, then
copy drawings with as little code as possible, in the spirit of CSSBattle. All lessons, drawings
and code are original to this project.

**Tool id:** `css` · **Crates:** `jt-css-engine`, `jt-css`

## Lessons

Sixteen lessons, 26 exercises.

| Part | Lessons |
|---|---|
| **HTML basics** | Tags · boxes inside boxes · attributes and links |
| **CSS basics** | Rules · selectors · colours · the box model · flex |
| **Drawing with CSS** | Round corners and circles · positions · transformations · shadows · gradients · triangles and `clip-path` · `::before` and `::after` · keeping it short |

The third part covers what the battles need most.

## Battles

Eighteen drawings of 400 × 300 pixels, on three levels, from a rectangle in a corner to a ghost.

- ★ at least 90 % match, ★★ at least 97.5 %, ★★★ and the code is short: at most a quarter more
  characters than the model's code. Spaces and line breaks are free, so tidy code costs
  nothing.
- The match is the share of right pixels **among those that matter**: a background left as it
  is counts for nothing, so an empty page is worth 0 %, and painting outside the shape costs.

## Student view

- **Lessons**: each example is an editor next to its result. Exercises list their goals, ticked
  live; only "Valider" is recorded.
- **Battles**: the gallery, then the editor, the result and the model. *Compare* slides the
  model over the result, *Differences* leaves black what is right. Moving the mouse over the
  model gives positions in pixels. The colours are listed, to copy.
- **Playground**: an editor without instructions. Not recorded.

The editor points at mistakes line by line, in plain words: "La propriété « widht » n'existe
pas. Voulais-tu écrire « width » ?". It is the browser's own display that shows the result, so
any HTML and CSS can be tried.

Code not submitted yet survives a change of tab or lesson, not leaving the page. Submitted code
comes back at the next visit.

## Teacher view

- **Class settings**: how many lessons are open; hints; number of failures before the solution
  appears (0: never); battles open or not.
- **Exercises passed**, students × lessons, and **stars**, students × battles.
- **A student** (click the row): every exercise and battle, with the code and its result.
- **Where students get stuck**: exercises tried and not passed.

Teachers trying the student view have everything open.

## Engine (`jt-css-engine`)

| Module | Role |
|---|---|
| `html` | Reads the page; forgiving like a browser, but names each mistake |
| `css` | Reads rules, selectors and values |
| `style`, `color` | The properties and what their values mean |
| `cascade` | Which rule wins for which element; variables; inheritance |
| `layout` | Where each box goes, computed by the `taffy` crate |
| `paint` | Draws the boxes, pixel by pixel |
| `render` | From the code to the picture, and the comparison of two pictures |
| `problem` | The mistakes, explained in French and English |
| `course`, `battles`, `check` | The lessons, the drawings, the correction |

Why our own renderer: [ADR 0008](../adr/0008-css-renderer.md).

**Limits**: 10,000 bytes of code, 400 nodes, 32 levels, 400 pieces in a value once its variables
are replaced, and a budget of work for the drawing. Beyond, the page is not drawn and the tool
says that it is too heavy.

**Not drawn** by the checker, though the browser shows them: text, images, filters, blending,
animations, 3D, `float`, tables, `order`, `minmax()`. In a drawing, the tool warns about them.

**Adding an exercise or a battle** takes an entry in `course` or `battles`. Tests check that
every solution passes, every starting code fails, and no code contains a mistake. Ids are
stored with the results: never rename them.

### Checking the drawings

After a change to `layout`, `paint` or the version of `taffy`, compare the engine with a real
browser:

```sh
cargo run -p jt-css-engine --example export -- target/css-export
```

It writes `engine.ppm` (our drawings) and `browser.html` (the same pages in frames). Photograph
the second with a Chromium browser, in a window of the size printed by the command:

```sh
msedge --headless --hide-scrollbars --force-device-scale-factor=1 --window-size=2400,2700 \
  --screenshot=browser.png "file:///…/target/css-export/browser.html"
```

The two pictures must differ only on edges: a browser does not smooth sharp gradients, we do.
Done on 2 January 2027 with Edge, on 54 drawings.

## Server functions and trust

| Function | Who | What it does |
|---|---|---|
| `my_overview` | tool access | Settings and progress of the signed-in user |
| `submit_exercise` | tool access | Refuses closed lessons; reads and draws the code, records the result |
| `submit_battle` | tool access | Refuses if the battles are closed; draws the code, records the score |
| `class_overview`, `save_settings` | teacher who owns the class | The teacher view |

The browser sends code, never a score. The models are part of the program sent to the browser: a
determined student could dig them out. This is practice, not an exam.

**Students' code is shown to the teacher**, so it is treated as hostile: it is displayed in an
`<iframe sandbox="">` (no scripts, no forms, no navigation of the page around it) with a policy
that loads nothing from anywhere.

## Recorded activity

- `exercise_checked` V1 `{ exercise, passed, code }`
- `battle_played` V1 `{ battle, similarity, chars, stars, code }`

## Ideas for later

- Battles drawn by the teacher or by students.
- A lesson on text: fonts, line height, lists (graded by style, as in the first lessons).
- Responsive pages and media queries.
