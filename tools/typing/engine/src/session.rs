//! A typing session: the student types a target text, one keystroke at a time.
//!
//! Dactylo uses the "stop on error" rule usual for beginners: a wrong key is counted as a
//! mistake and the cursor stays where it is until the right key is pressed. So the text is
//! always typed correctly in the end, and accuracy is simply
//! `correct keystrokes / all keystrokes`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One character typed by the student, with its time in milliseconds since an arbitrary
/// origin (the page uses `performance.now()`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keystroke {
    /// The character produced by the key press (after dead-key composition).
    pub ch: char,
    /// Time in milliseconds.
    pub at_ms: u32,
}

/// What a keystroke did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Right character; the cursor moved on.
    Correct,
    /// Wrong character; counted as a mistake, the cursor did not move.
    Wrong,
    /// Right character, and it was the last one.
    Finished,
    /// The session was already finished.
    Ignored,
}

/// Results of a session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    /// Characters of the target text typed correctly.
    pub chars: u32,
    /// Wrong keystrokes.
    pub errors: u32,
    /// Time from the first to the last keystroke, in milliseconds.
    pub duration_ms: u32,
    /// Words per minute, with the usual convention that a word is 5 characters.
    pub wpm: f64,
    /// `correct / (correct + errors)` between 0.0 and 1.0 (1.0 before any keystroke).
    pub accuracy: f64,
    /// Mistakes per *expected* character: `{'k': 3}` means "missed k three times".
    pub errors_by_char: BTreeMap<char, u32>,
}

/// A session in progress.
#[derive(Debug, Clone)]
pub struct Session {
    target: Vec<char>,
    pos: usize,
    errors: u32,
    errors_by_char: BTreeMap<char, u32>,
    first_ms: Option<u32>,
    last_ms: u32,
}

impl Session {
    /// Starts a session on `target`.
    pub fn new(target: &str) -> Self {
        Self {
            target: target.chars().collect(),
            pos: 0,
            errors: 0,
            errors_by_char: BTreeMap::new(),
            first_ms: None,
            last_ms: 0,
        }
    }

    /// The character to type next, or `None` when finished.
    pub fn expected(&self) -> Option<char> {
        self.target.get(self.pos).copied()
    }

    /// How many characters are already typed.
    pub fn position(&self) -> usize {
        self.pos
    }

    /// Length of the target text in characters.
    pub fn len(&self) -> usize {
        self.target.len()
    }

    /// Whether the target text is empty.
    pub fn is_empty(&self) -> bool {
        self.target.is_empty()
    }

    /// Whether the whole text is typed.
    pub fn is_finished(&self) -> bool {
        self.pos >= self.target.len()
    }

    /// Feeds one keystroke.
    pub fn press(&mut self, key: Keystroke) -> Outcome {
        let Some(expected) = self.expected() else {
            return Outcome::Ignored;
        };
        self.first_ms.get_or_insert(key.at_ms);
        self.last_ms = key.at_ms;
        if key.ch == expected {
            self.pos += 1;
            if self.is_finished() {
                Outcome::Finished
            } else {
                Outcome::Correct
            }
        } else {
            self.errors += 1;
            *self.errors_by_char.entry(expected).or_default() += 1;
            Outcome::Wrong
        }
    }

    /// Statistics so far (usable live during the session).
    pub fn stats(&self) -> Stats {
        let chars = self.pos as u32;
        let duration_ms = self.first_ms.map_or(0, |f| self.last_ms.saturating_sub(f));
        let minutes = f64::from(duration_ms) / 60_000.0;
        let wpm = if minutes > 0.0 {
            f64::from(chars) / 5.0 / minutes
        } else {
            0.0
        };
        let total = chars + self.errors;
        let accuracy = if total == 0 {
            1.0
        } else {
            f64::from(chars) / f64::from(total)
        };
        Stats {
            chars,
            errors: self.errors,
            duration_ms,
            wpm,
            accuracy,
            errors_by_char: self.errors_by_char.clone(),
        }
    }
}

/// Why a keystroke log was rejected by [`replay`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayError {
    /// The log does not type the whole text.
    Unfinished,
    /// Keystrokes continue after the end of the text.
    TrailingKeys,
    /// Times go backwards.
    TimeTravel,
    /// Faster than any human (more than 300 WPM): almost certainly forged.
    TooFast,
    /// Far too many keystrokes for the text (more than ten per character).
    TooManyKeys,
}

/// Recomputes the statistics of a finished session from its keystroke log. The server uses
/// it so that the browser cannot simply claim a score.
pub fn replay(target: &str, keys: &[Keystroke]) -> Result<Stats, ReplayError> {
    let mut session = Session::new(target);
    if keys.len() > session.len().saturating_mul(10).max(10) {
        return Err(ReplayError::TooManyKeys);
    }
    let mut previous = 0;
    for (i, key) in keys.iter().enumerate() {
        if key.at_ms < previous {
            return Err(ReplayError::TimeTravel);
        }
        previous = key.at_ms;
        if session.press(*key) == Outcome::Ignored {
            return Err(ReplayError::TrailingKeys);
        }
        if session.is_finished() && i + 1 < keys.len() {
            return Err(ReplayError::TrailingKeys);
        }
    }
    if !session.is_finished() {
        return Err(ReplayError::Unfinished);
    }
    let stats = session.stats();
    if stats.chars >= 10 && stats.wpm > 300.0 {
        return Err(ReplayError::TooFast);
    }
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn keys(text: &str, every_ms: u32) -> Vec<Keystroke> {
        text.chars()
            .enumerate()
            .map(|(i, ch)| Keystroke {
                ch,
                at_ms: i as u32 * every_ms,
            })
            .collect()
    }

    #[test]
    fn wrong_keys_do_not_move_the_cursor() {
        let mut s = Session::new("ab");
        assert_eq!(s.press(Keystroke { ch: 'x', at_ms: 0 }), Outcome::Wrong);
        assert_eq!(s.position(), 0);
        assert_eq!(
            s.press(Keystroke {
                ch: 'a',
                at_ms: 100
            }),
            Outcome::Correct
        );
        assert_eq!(
            s.press(Keystroke {
                ch: 'b',
                at_ms: 200
            }),
            Outcome::Finished
        );
        assert_eq!(
            s.press(Keystroke {
                ch: 'b',
                at_ms: 300
            }),
            Outcome::Ignored
        );
        let st = s.stats();
        assert_eq!((st.chars, st.errors), (2, 1));
        assert!((st.accuracy - 2.0 / 3.0).abs() < 1e-9);
        assert_eq!(st.errors_by_char.get(&'a'), Some(&1));
    }

    #[test]
    fn wpm_uses_five_characters_per_word() {
        // 60 characters in 60 seconds (first to last keystroke) = 12 words per minute.
        let text: String = "a".repeat(61);
        let st = replay(&text, &keys(&text, 1000)).expect("valid");
        assert!((st.wpm - 61.0 / 5.0).abs() < 1e-9);
        assert_eq!(st.duration_ms, 60_000);
    }

    #[test]
    fn replay_rejects_forged_logs() {
        assert_eq!(
            replay("abc", &keys("ab", 200)),
            Err(ReplayError::Unfinished)
        );
        assert_eq!(
            replay("ab", &keys("abc", 200)),
            Err(ReplayError::TrailingKeys)
        );
        let mut back = keys("abc", 200);
        back[2].at_ms = 10;
        assert_eq!(replay("abc", &back), Err(ReplayError::TimeTravel));
        let text = "abcdefghijklmnop";
        assert_eq!(replay(text, &keys(text, 1)), Err(ReplayError::TooFast));
        let spam: Vec<_> = (0..100).map(|i| Keystroke { ch: 'z', at_ms: i }).collect();
        assert_eq!(replay("ab", &spam), Err(ReplayError::TooManyKeys));
    }

    proptest! {
        #[test]
        fn perfect_typing_is_fully_accurate(text in "[a-z ]{1,80}", ms in 50u32..500) {
            let st = replay(&text, &keys(&text, ms)).expect("valid");
            prop_assert_eq!(st.accuracy, 1.0);
            prop_assert_eq!(st.errors, 0);
            prop_assert_eq!(st.chars as usize, text.chars().count());
            prop_assert!(st.wpm >= 0.0);
        }

        #[test]
        fn accuracy_stays_between_zero_and_one(text in "[a-z]{1,40}", noise in proptest::collection::vec(any::<bool>(), 0..80)) {
            let mut s = Session::new(&text);
            let mut t = 0;
            for wrong in noise {
                t += 100;
                let ch = if wrong { '#' } else { s.expected().unwrap_or('#') };
                s.press(Keystroke { ch, at_ms: t });
            }
            let st = s.stats();
            prop_assert!((0.0..=1.0).contains(&st.accuracy));
        }
    }
}
