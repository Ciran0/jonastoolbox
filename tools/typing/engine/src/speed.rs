//! The speed test: type freely for a given time, a given number of words, or a quotation.
//!
//! Unlike a lesson, a mistake does not stop the student: the text is typed word by word,
//! Space goes to the next word, and Backspace corrects (also in an earlier word that has a
//! mistake). [`SpeedTest`] records the keys it accepts; [`grade`] plays them again on the
//! server.

use crate::session::{Keystroke, ReplayError};
use crate::words::{QUOTES, Quote, WORDS};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// "Delete one character", in the log of keys.
pub const BACKSPACE: char = '\u{8}';
/// "Delete the word" (Ctrl+Backspace), in the log of keys.
pub const DELETE_WORD: char = '\u{7f}';
/// Most keys recorded in one test.
pub const MAX_KEYS: usize = 6_000;
/// Letters that can be typed after the end of a word.
const MAX_EXTRA: usize = 8;

/// What ends the test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// Random words, for this many seconds.
    Time(u16),
    /// This many random words.
    Words(u16),
    /// The quotation with this id.
    Quote(u16),
}

impl Mode {
    /// Accepted durations, in seconds.
    pub const TIME: std::ops::RangeInclusive<u16> = 10..=300;
    /// Accepted numbers of words.
    pub const WORDS: std::ops::RangeInclusive<u16> = 5..=200;

    /// Whether the numbers are in their range and the quotation exists.
    pub fn is_valid(self) -> bool {
        match self {
            Mode::Time(s) => Self::TIME.contains(&s),
            Mode::Words(n) => Self::WORDS.contains(&n),
            Mode::Quote(id) => quote(id).is_some(),
        }
    }

    /// The words to type. The same seed always gives the same words.
    pub fn text(self, seed: u32) -> Vec<String> {
        match self {
            // Enough for 240 words per minute.
            Mode::Time(s) => random_words(seed, usize::from(s) * 4),
            Mode::Words(n) => random_words(seed, usize::from(n)),
            Mode::Quote(id) => quote(id).map_or_else(Vec::new, |q| {
                q.text.split(' ').map(str::to_string).collect()
            }),
        }
    }

    /// Length of a timed test in milliseconds.
    pub fn limit_ms(self) -> Option<u32> {
        match self {
            Mode::Time(s) => Some(u32::from(s) * 1_000),
            _ => None,
        }
    }
}

/// A quotation by id.
pub fn quote(id: u16) -> Option<&'static Quote> {
    QUOTES.iter().find(|q| q.id == id)
}

/// Lengths of quotation to choose from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuoteLength {
    /// Under 100 characters.
    Short,
    /// 100 to 189 characters.
    Medium,
    /// 190 characters or more.
    Long,
}

impl QuoteLength {
    /// Whether a quotation has this length.
    pub fn matches(self, q: &Quote) -> bool {
        let n = q.text.chars().count();
        self == match n {
            0..100 => QuoteLength::Short,
            100..190 => QuoteLength::Medium,
            _ => QuoteLength::Long,
        }
    }

    /// A quotation of this length, chosen by the seed.
    pub fn pick(self, seed: u32) -> Mode {
        let ids: Vec<u16> = QUOTES
            .iter()
            .filter(|q| self.matches(q))
            .map(|q| q.id)
            .collect();
        let i = next(&mut u64::from(seed)) as usize % ids.len().max(1);
        Mode::Quote(ids.get(i).copied().unwrap_or(QUOTES[0].id))
    }
}

/// SplitMix64: small, and the same in the browser and on the server.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    (z ^ (z >> 31)) >> 1
}

fn random_words(seed: u32, n: usize) -> Vec<String> {
    let mut state = u64::from(seed);
    let mut out: Vec<String> = Vec::with_capacity(n);
    while out.len() < n {
        // The remainder fits in usize on every platform.
        let word = WORDS[(next(&mut state) % WORDS.len() as u64) as usize];
        // Never the same word twice in a row.
        if out.last().is_none_or(|w| w != word) {
            out.push(word.to_string());
        }
    }
    out
}

/// Results of a test.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeedStats {
    /// Words per minute, counting only words typed right (5 characters = 1 word).
    pub wpm: f64,
    /// Words per minute, counting every character typed.
    pub raw_wpm: f64,
    /// Right keys out of all keys (Backspace aside), between 0.0 and 1.0. A corrected
    /// mistake still counts.
    pub accuracy: f64,
    /// Wrong keys.
    pub errors: u32,
    /// Duration in milliseconds.
    pub duration_ms: u32,
    /// Mistakes per expected character.
    pub errors_by_char: BTreeMap<char, u32>,
}

/// A test in progress.
#[derive(Debug, Clone)]
pub struct SpeedTest {
    mode: Mode,
    words: Vec<Vec<char>>,
    /// What was typed for each word up to the current one.
    typed: Vec<Vec<char>>,
    keys: Vec<Keystroke>,
    right: u32,
    errors_by_char: BTreeMap<char, u32>,
    last_ms: u32,
    finished: bool,
}

impl SpeedTest {
    /// Starts a test.
    pub fn new(mode: Mode, seed: u32) -> Self {
        let words: Vec<Vec<char>> = mode
            .text(seed)
            .iter()
            .map(|w| w.chars().collect())
            .collect();
        Self {
            mode,
            finished: words.is_empty(),
            words,
            typed: vec![Vec::new()],
            keys: Vec::new(),
            right: 0,
            errors_by_char: BTreeMap::new(),
            last_ms: 0,
        }
    }

    /// The words to type.
    pub fn words(&self) -> &[Vec<char>] {
        &self.words
    }

    /// Position of the word being typed.
    pub fn current(&self) -> usize {
        self.typed.len() - 1
    }

    /// What was typed for a word (`None`: not reached yet).
    pub fn typed(&self, word: usize) -> Option<&[char]> {
        self.typed.get(word).map(Vec::as_slice)
    }

    /// The keys accepted so far, to send to the server.
    pub fn keys(&self) -> &[Keystroke] {
        &self.keys
    }

    /// Whether the text is typed or the time is over.
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Ends a timed test (the clock is the caller's).
    pub fn time_over(&mut self) {
        if self.mode.limit_ms().is_some() {
            self.finished = true;
        }
    }

    /// Feeds one key; times count from the first one. `false`: the key had no effect and
    /// is not recorded.
    pub fn press(&mut self, key: Keystroke) -> bool {
        if self.finished || self.keys.len() >= MAX_KEYS {
            return false;
        }
        if self.mode.limit_ms().is_some_and(|l| key.at_ms > l) {
            self.finished = true;
            return false;
        }
        let accepted = match key.ch {
            BACKSPACE => self.erase(false),
            DELETE_WORD => self.erase(true),
            ch => self.character(ch),
        };
        if accepted {
            self.keys.push(key);
            self.last_ms = key.at_ms;
        }
        accepted
    }

    fn erase(&mut self, whole_word: bool) -> bool {
        let i = self.current();
        if self.typed[i].is_empty() {
            // Going back is only useful when the previous word has a mistake.
            if i == 0 || self.typed[i - 1] == self.words[i - 1] {
                return false;
            }
            self.typed.pop();
            if whole_word {
                self.typed[i - 1].clear();
            }
        } else if whole_word {
            self.typed[i].clear();
        } else {
            self.typed[i].pop();
        }
        true
    }

    fn character(&mut self, ch: char) -> bool {
        let i = self.current();
        let (word, typed) = (&self.words[i], &mut self.typed[i]);
        // A second space, or too many letters: nothing happens.
        if (ch == ' ' && typed.is_empty()) || (ch != ' ' && typed.len() >= word.len() + MAX_EXTRA) {
            return false;
        }
        let expected = word.get(typed.len()).copied().unwrap_or(' ');
        if ch == expected {
            self.right += 1;
        } else {
            *self.errors_by_char.entry(expected).or_default() += 1;
        }
        let last = i + 1 == self.words.len();
        if ch != ' ' {
            typed.push(ch);
            self.finished = last && typed == word;
        } else if last {
            self.finished = true;
        } else {
            self.typed.push(Vec::new());
        }
        true
    }

    /// Characters of the words typed right, with the spaces between them; in the word
    /// being typed, its beginning if it is right.
    fn right_chars(&self) -> usize {
        let current = self.current();
        self.typed
            .iter()
            .zip(&self.words)
            .enumerate()
            .map(|(i, (typed, word))| {
                if i == current {
                    if word.starts_with(typed) {
                        typed.len()
                    } else {
                        0
                    }
                } else if typed == word {
                    word.len() + 1
                } else {
                    0
                }
            })
            .sum()
    }

    /// Results at a time in milliseconds since the first key.
    pub fn stats_at(&self, ms: u32) -> SpeedStats {
        let errors: u32 = self.errors_by_char.values().sum();
        let all = self.right + errors;
        let per_minute = |chars: f64| {
            if ms == 0 {
                0.0
            } else {
                chars / 5.0 * 60_000.0 / f64::from(ms)
            }
        };
        SpeedStats {
            wpm: per_minute(self.right_chars() as f64),
            raw_wpm: per_minute(f64::from(all)),
            accuracy: if all == 0 {
                1.0
            } else {
                f64::from(self.right) / f64::from(all)
            },
            errors,
            duration_ms: ms,
            errors_by_char: self.errors_by_char.clone(),
        }
    }

    /// Results of a finished test: over the whole time of a timed test, otherwise up to
    /// the last key.
    pub fn result(&self) -> SpeedStats {
        self.stats_at(self.mode.limit_ms().unwrap_or(self.last_ms))
    }
}

/// Recomputes the results from the log of keys, on the server.
pub fn grade(mode: Mode, seed: u32, keys: &[Keystroke]) -> Result<SpeedStats, ReplayError> {
    if keys.len() > MAX_KEYS {
        return Err(ReplayError::TooManyKeys);
    }
    if !mode.is_valid() || keys.first().is_none_or(|k| k.at_ms != 0) {
        return Err(ReplayError::Unfinished);
    }
    let mut test = SpeedTest::new(mode, seed);
    let mut previous = 0;
    for key in keys {
        if key.at_ms < previous {
            return Err(ReplayError::TimeTravel);
        }
        previous = key.at_ms;
        if !test.press(*key) {
            return Err(ReplayError::TrailingKeys);
        }
    }
    test.time_over();
    if !test.is_finished() {
        return Err(ReplayError::Unfinished);
    }
    let stats = test.result();
    if stats.duration_ms == 0 || stats.raw_wpm > 300.0 {
        return Err(ReplayError::TooFast);
    }
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BELGIAN_AZERTY;
    use proptest::prelude::*;

    fn type_in(t: &mut SpeedTest, text: &str, every: u32) {
        for ch in text.chars() {
            let at_ms = t.keys().last().map_or(0, |k| k.at_ms + every);
            t.press(Keystroke { ch, at_ms });
        }
    }

    #[test]
    fn words_and_quotations_can_be_typed_on_the_keyboard() {
        let all = WORDS.iter().copied().chain(QUOTES.iter().map(|q| q.text));
        for text in all {
            for ch in text.chars() {
                assert!(BELGIAN_AZERTY.strokes(ch).is_some(), "{ch:?} in {text}");
            }
            assert!(!text.contains("  ") && text.trim() == text, "{text}");
        }
        let mut words = WORDS.to_vec();
        words.sort_unstable();
        words.dedup();
        assert_eq!(words.len(), WORDS.len(), "a word is there twice");
        for (i, q) in QUOTES.iter().enumerate() {
            assert!(QUOTES[..i].iter().all(|o| o.id != q.id), "id {}", q.id);
        }
        for l in [QuoteLength::Short, QuoteLength::Medium, QuoteLength::Long] {
            assert!(QUOTES.iter().filter(|q| l.matches(q)).count() >= 5, "{l:?}");
            assert!(l.pick(7).is_valid());
        }
    }

    #[test]
    fn a_perfect_word_test() {
        let mode = Mode::Words(10);
        let text = mode.text(3).join(" ");
        let mut t = SpeedTest::new(mode, 3);
        type_in(&mut t, &text, 200);
        assert!(t.is_finished(), "ends with the last letter");
        let s = grade(mode, 3, t.keys()).expect("valid");
        assert_eq!(s, t.result());
        assert_eq!((s.accuracy, s.errors), (1.0, 0));
        // 5 characters a second = 60 words per minute, give or take the first key.
        assert!((s.wpm - 60.0).abs() < 3.0 && s.wpm == s.raw_wpm, "{s:?}");
    }

    #[test]
    fn mistakes_can_be_corrected_but_still_count() {
        let mode = Mode::Quote(QUOTES[0].id);
        let first = mode.text(0)[0].clone();
        let mut t = SpeedTest::new(mode, 0);
        type_in(&mut t, "#", 100);
        t.press(Keystroke {
            ch: BACKSPACE,
            at_ms: 100,
        });
        type_in(&mut t, &first, 100);
        assert_eq!(t.typed(0).map(<[char]>::len), Some(first.chars().count()));
        let s = t.stats_at(1_000);
        assert_eq!(s.errors, 1);
        assert!(s.wpm > 0.0 && s.accuracy < 1.0);
    }

    #[test]
    fn a_wrong_word_is_worth_nothing_and_can_be_reopened() {
        let mut t = SpeedTest::new(Mode::Words(10), 1);
        type_in(&mut t, "# ", 100);
        assert_eq!(t.current(), 1);
        assert_eq!(t.stats_at(1_000).wpm, 0.0);
        assert!(
            !t.press(Keystroke {
                ch: ' ',
                at_ms: 300
            }),
            "second space"
        );
        assert!(t.press(Keystroke {
            ch: BACKSPACE,
            at_ms: 400
        }));
        assert_eq!((t.current(), t.typed(0)), (0, Some(&['#'][..])));
        t.press(Keystroke {
            ch: DELETE_WORD,
            at_ms: 500,
        });
        let word: String = t.words()[0].iter().collect();
        type_in(&mut t, &format!("{word} "), 100);
        assert!(
            !t.press(Keystroke {
                ch: BACKSPACE,
                at_ms: 9_000
            }),
            "a right word stays"
        );
    }

    #[test]
    fn a_timed_test_counts_its_whole_duration() {
        let mode = Mode::Time(15);
        let text = mode.text(5).join(" ");
        let mut t = SpeedTest::new(mode, 5);
        type_in(&mut t, &text, 200);
        assert!(t.is_finished());
        assert!(t.keys().iter().all(|k| k.at_ms <= 15_000));
        let s = grade(mode, 5, t.keys()).expect("valid");
        assert_eq!(s.duration_ms, 15_000);
        let few = grade(mode, 5, &t.keys()[..10]).expect("stopped typing early");
        assert!(few.wpm < 10.0);
    }

    #[test]
    fn forged_logs_are_refused() {
        let mode = Mode::Words(10);
        let mut t = SpeedTest::new(mode, 9);
        type_in(&mut t, &mode.text(9).join(" "), 150);
        let good = t.keys().to_vec();
        assert!(grade(mode, 9, &good).is_ok());
        assert_eq!(grade(mode, 9, &good[..20]), Err(ReplayError::Unfinished));
        assert_eq!(grade(mode, 9, &[]), Err(ReplayError::Unfinished));
        assert_eq!(
            grade(Mode::Words(1), 9, &good),
            Err(ReplayError::Unfinished)
        );
        let mut fast = good.clone();
        fast.iter_mut().for_each(|k| k.at_ms /= 10);
        assert_eq!(grade(mode, 9, &fast), Err(ReplayError::TooFast));
        let mut longer = good.clone();
        longer.push(Keystroke {
            ch: 'a',
            at_ms: 900_000,
        });
        assert_eq!(grade(mode, 9, &longer), Err(ReplayError::TrailingKeys));
        let mut back = good;
        back[5].at_ms = 0;
        assert_eq!(grade(mode, 9, &back), Err(ReplayError::TimeTravel));
    }

    proptest! {
        #[test]
        fn any_keys_replay_the_same(
            keys in proptest::collection::vec((0usize..6, 30u32..400), 1..300),
            seed in any::<u32>(),
        ) {
            let mode = Mode::Time(30);
            let mut t = SpeedTest::new(mode, seed);
            let mut at_ms = 0;
            for (kind, gap) in keys {
                let i = t.current();
                let typed = t.typed(i).map_or(0, <[char]>::len);
                let right = t.words()[i].get(typed).copied().unwrap_or(' ');
                let ch = [right, right, 'e', ' ', BACKSPACE, DELETE_WORD][kind];
                if t.press(Keystroke { ch, at_ms }) {
                    at_ms += gap;
                }
            }
            t.time_over();
            if let Ok(s) = grade(mode, seed, t.keys()) {
                prop_assert_eq!(&s, &t.result());
                prop_assert!((0.0..=1.0).contains(&s.accuracy) && s.wpm >= 0.0);
            }
        }
    }
}
