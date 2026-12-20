# Typing practice

Progressive touch-typing lessons in the spirit of TypingClub: learn the keyboard a few keys at
a time, then practise words, sentences and texts.

**Tool id:** `typing` · **Crates:** `jt-typing-engine`, `jt-typing`

## Scope (first version)

- A sequence of lessons grouped in units (home row, top row, bottom row, capitals, digits,
  punctuation, accented letters, real texts).
- An on-screen keyboard that highlights the next key and the finger to use.
- **Keyboard layouts:** Belgian AZERTY first (students' school machines), then French AZERTY
  and QWERTY. The layout is a per-class setting, overridable by the student at home.
- Live feedback: correct/incorrect characters, WPM, accuracy; a lesson is passed above
  teacher-set thresholds (per-class settings: minimum accuracy, target WPM).
- Stars (1-3) per lesson to motivate replays.

## Engine (`jt-typing-engine`)

Pure Rust, no UI:

- `Layout`: maps characters to physical keys, fingers and dead-key sequences (`^` + `e` = `ê`).
- `Session`: takes the target text and a stream of timestamped keystrokes; tracks cursor,
  errors and corrections.
- `Stats`: WPM (5 characters = 1 word), accuracy, errors per key, time per key.
- `Lesson` / `Unit` loaded from `content/typing/*.toml`, so new lessons need no Rust code.

Heavily unit- and property-tested (e.g. "typing the target perfectly always yields 100 %
accuracy", "WPM never negative").

## Recorded activity

`lesson_completed { lesson_id, wpm, accuracy, stars, errors_by_key, duration }`

## Teacher view

- Class grid: current lesson and best WPM per student.
- Per student: WPM/accuracy trend over time, keyboard heatmap of the most missed keys.
