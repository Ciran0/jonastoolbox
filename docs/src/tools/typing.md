# Dactylo (typing practice)

Progressive touch-typing lessons and a speed test. The lessons: learn the keyboard a few keys at a time, then practise
words, sentences and texts, without looking at the keys. In the spirit of classic typing
tutors, written for Belgian AZERTY keyboards and French-speaking students.

**Tool id:** `typing` · **Crates:** `jt-typing-engine` (`tools/typing/engine`),
`jt-typing` (`tools/typing/ui`) · **Name in the UI:** Dactylo

## For students

The page has two tabs, *Lessons* and *Speed test*.

### Lessons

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

### Speed test

Free typing against the clock, in the spirit of Monkeytype. The student chooses:

| Test | Options | Ends |
|---|---|---|
| Time | 15, 30, 60, 120 s, or any number from 10 to 300 | when the time is over |
| Words | 10, 25, 50, 100, or any number from 5 to 200 | with the last word |
| Quotation | short, medium, long | with the last word |

- Words are drawn at random from about 250 frequent French words. Quotations come from
  works in the public domain; the author and the work are shown with the result.
- The timer starts with the first key.
- **A mistake does not stop the student**, unlike in a lesson. Backspace corrects, also in
  the previous word if it has a mistake; Ctrl+Backspace deletes the word. Space goes to the
  next word. Escape gives a new text.
- The last word ends the test when it is right, or with Space.
- Results: WPM (only words typed right count), raw WPM (everything typed), accuracy (a
  corrected mistake still counts), mistakes, duration. Below, the student's last 50 tests
  with a curve of their speed.
- Every test is open to every student, and tests never unlock lessons. An unfinished test is
  not saved.

Teachers can open every lesson to try them. Their attempts are recorded like a student's but
do not appear in class statistics.

## For the teacher

The class page's progress grid shows, per student, the current lesson, the recent speed and
accuracy, the best speed test, and a completion bar. **Detailed statistics →** under the column title opens
`/teacher/classes/<id>/t/typing`:

| Column | Meaning |
|---|---|
| Current lesson | First lesson not passed yet (or *Course finished*) |
| Passed | Lessons passed out of 30, with a bar |
| WPM / Accuracy | Mean of the last 10 attempts (the student's current level) |
| Best WPM | Best speed in a lesson that was passed |
| Tests / Best test | Number of speed tests, and the best WPM in one |
| Time | Total typing time, tests included |
| Last session | Date of the last attempt or test |

Clicking a student shows:

- best stars, speed and accuracy, and the number of attempts, for each lesson tried;
- the keys they miss most, as a list and as a heat map on the keyboard (lessons and tests);
- **every speed test they finished**: date, kind of test, WPM, raw WPM, accuracy, mistakes
  and duration, with a curve of their speed.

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
- **`speed`**: `SpeedTest` takes the keys of a speed test, word by word, and gives
  `SpeedStats`. The text depends only on the `Mode` and a seed, so the server finds it again.
  - `grade(mode, seed, keystrokes)` recomputes the results. It rejects numbers out of range,
    unknown quotations, unfinished tests, keys that have no effect, time going backwards,
    over 300 WPM, more than 6,000 keys.
  - A timed test always counts its whole duration, even if the student stops early.
- **`words`**: the words and the quotations. A test checks that all can be typed on the
  layout. Quotations need an author dead for more than 70 years; **never change or reuse
  their `id`**, it is stored with the tests.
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

One `speed_test` record per finished speed test. `mode` is `{"time": seconds}`,
`{"words": number}` or `{"quote": id}`:

```json
{ "v": "1", "mode": { "time": 30 }, "wpm": 31.2, "raw_wpm": 35.0, "accuracy": 0.94,
  "errors": 4, "duration_ms": 30000, "errors_by_char": { "é": 3, " ": 1 } }
```

As for lessons, the server computes the results from the keystroke log and throws the log
away. The text is chosen by a seed that the browser sends: a cheating student could pick an
easy text, which does not matter for practice; treat the results as practice, not as an exam.

## Not done yet

- A per-class setting for minimum accuracy and target speed (the values are in the code).
- Other keyboard layouts (the student's home keyboard).
- Charts of a student's progress in the lessons over time.
- English words and quotations.
