# Working memory

Short, adaptive games built on the tasks used in working-memory research. Students play at
the edge of their own capacity; the teacher chooses the games and the pace per class and
follows each student's level over time.

**Tool id:** `memory` · **Crates:** `jt-memory-engine` (`tools/memory/engine`),
`jt-memory` (`tools/memory/ui`)

## What the research says (and how the tool uses it)

Working memory is the ability to hold and handle a few pieces of information for a few
seconds (Baddeley & Hitch's multi-component model: a verbal store, a visuospatial store and
an attentional "central executive"). It is measured with a small set of well-studied tasks,
which this tool reproduces:

| Game (id) | Paradigm | Measures | Level |
|---|---|---|---|
| Digit span (`digits`) | Forward digit span (Wechsler scales; Cogmed) | verbal storage | sequence length |
| Backward digits (`digits-backward`) | Backward digit span | verbal storage + manipulation | sequence length |
| Corsi blocks (`corsi`) | Corsi block-tapping (Corsi, 1972) | visuospatial sequences | sequence length |
| Backward blocks (`corsi-backward`) | Backward Corsi | visuospatial + manipulation | sequence length |
| Pattern grid (`matrix`) | Visual Patterns Test (Della Sala et al., 1999) | static visual memory | cells to remember |
| N-back (`n-back`) | Spatial n-back | updating | *n* |
| Dual n-back (`dual-n-back`) | Dual n-back (Jaeggi et al., 2008) | updating, two streams | *n* |
| Operation span (`operation-span`) | Automated OSPAN (Unsworth et al., 2005) | storage while processing (complex span) | set size |

**Adaptive difficulty.** Training programmes keep the task at the limit of each person's
capacity (Klingberg et al., 2005, the basis of Cogmed; Jaeggi et al., 2008). The tool uses:

- span-like games: two correct trials in a row → one item more; two failures in a row →
  one item less (a 2-up/2-down staircase, which settles where the student succeeds about
  half the time — the usual definition of a span);
- n-back: after each block of 20 + *n* steps with 6 targets per stream, fewer than 3
  mistakes in every stream → *n* + 1, more than 5 in one stream → *n* − 1 (Jaeggi et al.,
  2008);
- each session starts where the previous one ended.

**Timings** follow the published tasks at "normal" speed: about one item per second for
spans, 500 ms stimuli every 3 s for n-back, a time limit per equation in the operation span.
Teachers can slow everything down by 30 % (or speed it up by 25 %).

**Honest expectations.** Meta-analyses agree that training improves the trained tasks and
closely related ones (*near transfer*), but find little or no improvement of intelligence,
attention or school results (*far transfer*): Melby-Lervåg & Hulme (2013),
Melby-Lervåg, Redick & Hulme (2016), Sala & Gobet (2017, 2020), Simons et al. (2016).
Transfer appears mostly between tasks that share the same structure (e.g. backward span to
backward span). The tool is therefore presented as practice and play — a way to understand
and notice one's own memory — never as a way to "get smarter". The teacher view says so.

References:

- Baddeley, A. D., & Hitch, G. (1974). Working memory. *Psychology of Learning and
  Motivation, 8*.
- Corsi, P. M. (1972). *Human memory and the medial temporal region of the brain*
  (doctoral dissertation, McGill University).
- Della Sala, S., Gray, C., Baddeley, A., Allamano, N., & Wilson, L. (1999). Pattern span:
  a tool for unwelding visuo-spatial memory. *Neuropsychologia, 37*(10).
- Jaeggi, S. M., Buschkuehl, M., Jonides, J., & Perrig, W. J. (2008). Improving fluid
  intelligence with training on working memory. *PNAS, 105*(19).
- Klingberg, T., et al. (2005). Computerized training of working memory in children with
  ADHD. *Journal of the American Academy of Child & Adolescent Psychiatry, 44*(2).
- Melby-Lervåg, M., & Hulme, C. (2013). Is working memory training effective? A
  meta-analytic review. *Developmental Psychology, 49*(2).
- Melby-Lervåg, M., Redick, T. S., & Hulme, C. (2016). Working memory training does not
  improve performance on measures of intelligence or other measures of "far transfer".
  *Perspectives on Psychological Science, 11*(4).
- Sala, G., & Gobet, F. (2017). Working memory training in typically developing children:
  a meta-analysis of the available evidence. *Developmental Psychology, 53*(4).
- Simons, D. J., et al. (2016). Do "brain-training" programs work? *Psychological Science
  in the Public Interest, 17*(3).
- Unsworth, N., Heitz, R. P., Schrock, J. C., & Engle, R. W. (2005). An automated version
  of the operation span task. *Behavior Research Methods, 37*(3).

The games, their visuals and texts are original to this project; only the research
paradigms are reproduced.

## Student view (`/t/memory`)

- A menu of the games the class may play, each with its rules, the student's best level,
  number of sessions and a small chart of their recent bests.
- A session is a series of trials (span games, default 14) or blocks (n-back, default 3).
  After each trial: ✓ or ✗ and whether the level changed. At the end: best level passed,
  success rate, the level of the next session, and for the operation span the share of
  correct equations (with a reminder to keep it above 85 %, as in the OSPAN).
- Input: on-screen buttons everywhere; keyboard digits and Backspace for digit games; `A`
  (or `Q`, same key on AZERTY) for a position match and `L` for a letter match in n-back;
  letter keys, Backspace and Enter for the operation-span recall.
- Accessibility: lit cells and blocks are also outlined (colour is never the only cue);
  sound is optional; the pace can be slowed per class.

## Teacher view (`/teacher/classes/<id>/t/memory`)

- **Settings for the class** (stored in `class_tools.settings`, see
  [Adding a tool › Per-class settings](../adding-a-tool.md)): games offered, presentation
  speed, trials per session, n-back blocks per session, and whether the dual n-back letters
  are read aloud.
- **Results**: one row per student, one column per game: best level passed (number of
  sessions), total time, last session. Clicking a student shows, per game, their best and
  first levels, sessions, time and a chart of their best level per session.
- A short note on what the research says.

## Engine (`jt-memory-engine`)

- `games`: `GameId` (stable ids above), level ranges, the Corsi board, the letter sets.
- `trials`: `generate(game, seed, index, level) -> Trial` and
  `grade(trial, answer, backward) -> TrialResult`. Each trial has its own random stream
  (`SplitMix64::for_trial`), identical in the browser and on the server.
  N-back blocks contain exactly 6 targets per stream (2 shared in dual mode); digit
  sequences avoid repeats and runs (4-5-6); operation-span equations are
  `(a × b) ± c = r` or `(a ÷ b) ± c = r`, true half of the time, wrong results off by 1-3.
- `staircase`: the level rules above.
- `session`: `Session` (played live in the browser) and `replay(game, seed, start_level,
  answers)`, used by the server.
- `settings`: `MemorySettings` (validated: numbers clamped, games deduplicated) and the
  `Timings` of each speed.

## Server functions and trust

| Function | Guard | Does |
|---|---|---|
| `my_overview` | tool access | the class settings (defaults for teachers) and the student's results |
| `start_session(game)` | tool access + game allowed for the class | a fresh seed and the start level |
| `submit_session(game, seed, start_level, answers, duration_ms)` | tool access | replays the session, saves the record |
| `class_overview(class)` | teacher owns the class | settings and all students' results |
| `save_settings(class, settings)` | teacher owns the class | validates and saves the settings |

The browser's score is never trusted: the server regenerates every trial from the seed and
grades the answers itself. The start level sent back may not be higher than the one the
server computes from the student's history. Playing time is reported by the browser and
capped at two minutes per trial.

## Recorded activity

`session_finished` (v1): `game`, `seed`, `start_level`, `final_level`, `best_level`,
`trials`, `correct`, `accuracy`, `math_accuracy` (operation span), `duration_ms`. The
answers themselves are not kept. The record's `score` is the session accuracy; the progress
grid shows the last game played and its best level.

## Ideas for later

- Auditory letters for the dual n-back with recorded sounds, so it does not depend on the
  computer's voices.
- Other complex spans (symmetry span, reading span) and the running span.
- Per-student starting levels set by the teacher, and a printable summary.
