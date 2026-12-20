# Dactylo (typing practice)

Progressive touch-typing lessons: learn the keyboard a few keys at a time, then practise
words, sentences and texts, without looking at the keys. In the spirit of classic typing
tutors, written for Belgian AZERTY keyboards and French-speaking students.

**Tool id:** `typing` · **Crates:** `jt-typing-engine` (`tools/typing/engine`),
`jt-typing` (`tools/typing/ui`) · **Name in the UI:** Dactylo

## For students

- **Lesson list**: 30 lessons in 7 units: home row, top row, bottom row, capitals and
  punctuation, accents, digits and symbols, texts. A lesson unlocks when the previous one is
  passed. Each lesson shows its stars; *Continue* opens the first lesson not yet passed.
- **Lesson player**:
  - the text to type, with the current character highlighted;
  - an on-screen Belgian AZERTY keyboard, coloured by finger, that lights up the next key,
    plus Shift (on the *other* hand) or AltGr when needed;
  - the name of the finger to use;
  - live speed, accuracy and error count.
- **Stop on error**: a wrong key is counted as a mistake and the cursor waits for the right
  key. Backspace is not needed, and beginners cannot run ahead with mistakes.
- **Dead keys** work as on the real keyboard: `^` then `e` gives `ê`, and the guide shows
  both steps.
- **Stars**:

  | Stars | Condition |
  |---|---|
  | 0 | Not passed: accuracy under 85 %. Try again. |
  | ★ | Passed (accuracy at least 85 %). |
  | ★★ | Passed, plus *either* 95 % accuracy *or* the lesson's target speed. |
  | ★★★ | Passed, 95 % accuracy *and* the target speed. |

  Accuracy comes first: speed without precision builds bad habits.

Teachers can open every lesson to try them. Their attempts are recorded like a student's but
do not appear in class statistics.

## For the teacher

The class page's progress grid shows, per student, the current lesson, the recent speed and
accuracy, and a completion bar. **Detailed statistics →** under the column title opens
`/teacher/classes/<id>/t/typing`:

| Column | Meaning |
|---|---|
| Current lesson | First lesson not passed yet (or *Course finished*) |
| Passed | Lessons passed out of 30, with a bar |
| WPM / Accuracy | Mean of the last 10 attempts (the student's current level) |
| Best WPM | Best speed in a lesson that was passed |
| Time | Total typing time |
| Last session | Date of the last attempt |

Clicking a student shows:

- best stars, speed and accuracy, and the number of attempts, for each lesson tried;
- the keys they miss most, as a list and as a heat map on the keyboard.

WPM ("MPM" in French) counts a word as 5 characters, the usual convention.

## Engine (`jt-typing-engine`)

Pure Rust, no UI, shared by the browser (live feedback) and the server (validation).

- **`layout`**: `BELGIAN_AZERTY`. Every physical key, with the characters it types (base,
  Shift, AltGr), dead keys (`^`, `¨`) and the finger that presses it.
  - `strokes(ch)` returns the key presses for a character, e.g. two for `ê`.
  - `shift_key_for` gives the Shift on the other hand.
  - Another layout (French AZERTY, QWERTY) would be another `static Layout`.
- **`session`**: `Session` takes keystrokes one at a time (stop-on-error) and gives `Stats`:
  WPM, accuracy, errors per expected character.
  - `replay(text, keystrokes)` recomputes the stats of a finished attempt.
  - It rejects incomplete or forged logs: unfinished, keys after the end, time going
    backwards, over 300 WPM, more than ten keystrokes per character.
- **`lessons`**: `UNITS`, `LESSONS` (fixed texts, no randomness) and `stars()`. Tests
  guarantee that:
  - every lesson only uses keys already introduced;
  - every character can be typed on the layout;
  - every new key appears in its own lesson;
  - texts fit on one screen.

**Lesson ids are stored with every attempt: never rename one.** To add a lesson, insert a
new entry with a new id. Attempts on a removed lesson still count as practice time, not as
progress.

## Recorded activity

One `lesson_completed` record per finished attempt (`records.rs`, versioned with `v`):

```json
{ "v": "1", "lesson": "fj", "wpm": 23.4, "accuracy": 0.96, "stars": 2, "errors": 3,
  "duration_ms": 41250, "errors_by_char": { "j": 2, " ": 1 } }
```

The browser sends the keystroke log (character and time of each key). The server replays it
with the engine, computes the stars, saves only the results above, and throws the log
away. It also refuses a lesson that is still locked for that student.

## Not done yet

- A per-class setting for minimum accuracy and target speed (the values are in the code).
- Other keyboard layouts (the student's home keyboard).
- Charts of a student's progress over time.
