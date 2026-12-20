# Working-memory games

A set of short games that exercise working memory, with difficulty that adapts to each student.

**Tool id:** `memory` · **Crates:** `jt-memory-engine`, `jt-memory`

## Games (first version)

| Game | Principle | Difficulty knob |
|---|---|---|
| Digit span | Recall a sequence of digits, forward or backward | Sequence length |
| Spatial span (Corsi-style) | Repeat the order in which squares light up | Sequence length |
| Memory matrix | Remember which cells of a grid were lit | Grid size, number of cells |
| N-back | Say whether the current item matches the one *n* steps back | *n*, speed |
| Sequence echo | Repeat a growing sequence of colours/sounds | Length, speed |

All visuals and sounds are original. The games are presented as practice and fun, without
claims about improving intelligence.

## Engine (`jt-memory-engine`)

- A common `Game` trait: `next_trial()`, `submit(answer) -> Outcome`, `is_over()`, with a
  seeded random generator so a game is reproducible in tests.
- A shared **adaptive staircase** (e.g. two successes: harder, one failure: easier) used by all
  games, unit-tested on its own.
- Each game is one module implementing `Game`; adding a game means adding a module and
  registering it in the game list.

## Accessibility

Colour is never the only cue (shapes/positions too), sounds are optional, timings can be
slowed per class.

## Recorded activity

`game_played { game, max_level, accuracy, trials, duration }`

## Teacher view

Best and recent level per game and student; trend over time. Whether a class sees a given game
is a per-class setting.
