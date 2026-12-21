//! Trials: what is shown to the student, what they answer, and how an answer is graded.
//!
//! A trial is generated from the session seed, its index and the current level only, so
//! the server can regenerate exactly what the browser showed.

use crate::games::{GameId, GameKind, NBACK_CELLS, NBACK_LETTERS, OSPAN_LETTERS};
use crate::rng::SplitMix64;
use serde::{Deserialize, Serialize};

/// Number of steps of an n-back block: 20 + *n*, as in Jaeggi et al. (2008).
pub fn nback_block_len(n: u8) -> usize {
    20 + usize::from(n)
}

/// Targets (matches) per modality in an n-back block (Jaeggi et al. used 6 of 20 + n).
pub const NBACK_TARGETS: usize = 6;

/// What the student sees in one trial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trial {
    /// A sequence to recall: digits 0-9, or Corsi block indexes 0-8.
    Sequence {
        /// The items, in presentation order.
        items: Vec<u8>,
    },
    /// Cells of a square grid lit at the same time.
    Pattern {
        /// Grid side (3 to 7).
        side: u8,
        /// Lit cells (row-major indexes), sorted.
        cells: Vec<u8>,
    },
    /// One n-back block.
    NBack(NBackBlock),
    /// One operation-span set.
    OperationSpan {
        /// Equation then letter, `level` times.
        items: Vec<OspanItem>,
    },
}

/// A block of n-back steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NBackBlock {
    /// The *n* of this block.
    pub n: u8,
    /// Grid cell (index in a 3 × 3 grid, never the centre) at each step.
    pub positions: Vec<u8>,
    /// Letter (index in [`NBACK_LETTERS`]) at each step; empty for single n-back.
    pub letters: Vec<u8>,
}

impl NBackBlock {
    /// Whether step `i` is a position match.
    pub fn position_target(&self, i: usize) -> bool {
        i >= usize::from(self.n) && self.positions[i] == self.positions[i - usize::from(self.n)]
    }

    /// Whether step `i` is a letter match (always false in single n-back).
    pub fn letter_target(&self, i: usize) -> bool {
        !self.letters.is_empty()
            && i >= usize::from(self.n)
            && self.letters[i] == self.letters[i - usize::from(self.n)]
    }

    /// Number of steps.
    pub fn len(&self) -> usize {
        self.positions.len()
    }

    /// Whether the block has no steps (never true for generated blocks).
    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }
}

/// An equation of the operation span, e.g. `(3 × 2) + 1 = 7 ?`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Equation {
    /// First operand of the bracket.
    pub a: u8,
    /// Second operand of the bracket.
    pub b: u8,
    /// Bracket operation: multiplication (true) or exact division (false).
    pub multiply: bool,
    /// The number added (positive) or subtracted (negative) after the bracket.
    pub c: i8,
    /// The result shown to the student; may be wrong.
    pub shown: i16,
}

impl Equation {
    /// The true result.
    pub fn value(&self) -> i16 {
        let bracket = if self.multiply {
            i16::from(self.a) * i16::from(self.b)
        } else {
            i16::from(self.a) / i16::from(self.b.max(1))
        };
        bracket + i16::from(self.c)
    }

    /// Whether the shown result is correct.
    pub fn is_true(&self) -> bool {
        self.shown == self.value()
    }

    /// The equation as text, e.g. `"(3 × 2) + 1 = 7"`.
    pub fn text(&self) -> String {
        let op = if self.multiply { '×' } else { '÷' };
        let sign = if self.c < 0 { '−' } else { '+' };
        format!(
            "({} {op} {}) {sign} {} = {}",
            self.a,
            self.b,
            self.c.unsigned_abs(),
            self.shown
        )
    }
}

/// One step of an operation-span set: judge the equation, then remember the letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OspanItem {
    /// The equation to judge.
    pub equation: Equation,
    /// The letter to remember (index in [`OSPAN_LETTERS`]).
    pub letter: u8,
}

/// The student's answer to a trial. Its variant must match the trial's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    /// Items recalled, in the order given (for backward games: the reversed order).
    Sequence(Vec<u8>),
    /// Cells clicked (any order).
    Pattern(Vec<u8>),
    /// For each step: whether the student signalled a position / letter match.
    NBack {
        /// Position-match presses, one per step.
        position: Vec<bool>,
        /// Letter-match presses, one per step (empty for single n-back).
        letter: Vec<bool>,
    },
    /// Equation judgments (true = "correct", `None` = no answer in time) and letters
    /// recalled in order.
    OperationSpan {
        /// One judgment per equation.
        judgments: Vec<Option<bool>>,
        /// Letters recalled, as indexes in [`OSPAN_LETTERS`].
        recall: Vec<u8>,
    },
}

/// The grade of one answer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TrialResult {
    /// Whether the trial counts as passed for the level rules.
    pub correct: bool,
    /// Partial credit between 0.0 and 1.0 (items in the right place, correct decisions…).
    pub score: f64,
    /// Mistakes: wrong items, or for n-back the mistakes of the worse modality.
    pub errors: u32,
    /// Operation span only: equations judged correctly, out of [`TrialResult::judged`].
    pub math_correct: u32,
    /// Operation span only: number of equations.
    pub judged: u32,
}

impl TrialResult {
    fn simple(correct: bool, score: f64, errors: u32) -> Self {
        Self {
            correct,
            score,
            errors,
            math_correct: 0,
            judged: 0,
        }
    }
}

/// Why an answer could not be graded (it does not fit the trial: a tampered request).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WrongAnswer;

/// Grid side for a pattern of `cells` cells: the grid grows so that about a third to a half
/// of it is lit.
pub fn pattern_side(cells: u8) -> u8 {
    match cells {
        0..=4 => 3,
        5..=7 => 4,
        8..=11 => 5,
        12..=16 => 6,
        _ => 7,
    }
}

/// Generates trial `index` of the session `seed` for `game` at `level`.
pub fn generate(game: GameId, seed: u64, index: usize, level: u8) -> Trial {
    let mut rng = SplitMix64::for_trial(seed, index);
    let level = level.clamp(game.min_level(), game.max_level());
    match game.kind() {
        GameKind::DigitSequence => Trial::Sequence {
            items: digit_sequence(&mut rng, usize::from(level)),
        },
        GameKind::BlockSequence => Trial::Sequence {
            items: rng
                .distinct(9, usize::from(level))
                .into_iter()
                .map(|b| b as u8)
                .collect(),
        },
        GameKind::Pattern => {
            let side = pattern_side(level);
            let mut cells: Vec<u8> = rng
                .distinct(u32::from(side) * u32::from(side), usize::from(level))
                .into_iter()
                .map(|c| c as u8)
                .collect();
            cells.sort_unstable();
            Trial::Pattern { side, cells }
        }
        GameKind::NBack { dual } => Trial::NBack(nback_block(&mut rng, level, dual)),
        GameKind::OperationSpan => {
            let letters = rng.distinct(OSPAN_LETTERS.len() as u32, usize::from(level));
            Trial::OperationSpan {
                items: letters
                    .into_iter()
                    .map(|l| OspanItem {
                        equation: equation(&mut rng),
                        letter: l as u8,
                    })
                    .collect(),
            }
        }
    }
}

/// Digits without immediate repeats or runs like 4-5-6, which are easier to chunk.
fn digit_sequence(rng: &mut SplitMix64, len: usize) -> Vec<u8> {
    let mut items: Vec<u8> = Vec::with_capacity(len);
    while items.len() < len {
        let d = rng.below(10) as u8;
        let ok = match items.as_slice() {
            [.., prev] if *prev == d => false,
            [.., a, b] if i16::from(*b) - i16::from(*a) == i16::from(d) - i16::from(*b) => false,
            _ => true,
        };
        if ok {
            items.push(d);
        }
    }
    items
}

/// An n-back block with exactly [`NBACK_TARGETS`] matches per modality; in dual mode two of
/// them fall on the same steps, as in Jaeggi et al. (2008).
fn nback_block(rng: &mut SplitMix64, n: u8, dual: bool) -> NBackBlock {
    let len = nback_block_len(n);
    let n_us = usize::from(n);
    let candidates = (len - n_us) as u32;
    let pick = |rng: &mut SplitMix64, count: usize, exclude: &[usize]| -> Vec<usize> {
        let free: Vec<usize> = (n_us..len).filter(|i| !exclude.contains(i)).collect();
        rng.distinct(free.len() as u32, count)
            .into_iter()
            .map(|k| free[k as usize])
            .collect()
    };
    let (pos_targets, letter_targets) = if dual {
        let both: Vec<usize> = rng
            .distinct(candidates, 2)
            .into_iter()
            .map(|k| n_us + k as usize)
            .collect();
        let pos_only = pick(rng, NBACK_TARGETS - 2, &both);
        let exclude: Vec<usize> = both.iter().chain(&pos_only).copied().collect();
        let letter_only = pick(rng, NBACK_TARGETS - 2, &exclude);
        (
            both.iter().chain(&pos_only).copied().collect::<Vec<_>>(),
            both.iter().chain(&letter_only).copied().collect::<Vec<_>>(),
        )
    } else {
        (pick(rng, NBACK_TARGETS, &[]), Vec::new())
    };
    let stream = |rng: &mut SplitMix64, alphabet: &[u8], targets: &[usize]| -> Vec<u8> {
        let mut out: Vec<u8> = Vec::with_capacity(len);
        for i in 0..len {
            let item = if targets.contains(&i) {
                out[i - n_us]
            } else {
                // A non-target must differ from the item n steps back, or it would be an
                // unplanned match.
                loop {
                    let x = alphabet[rng.below(alphabet.len() as u32) as usize];
                    if i < n_us || x != out[i - n_us] {
                        break x;
                    }
                }
            };
            out.push(item);
        }
        out
    };
    let letter_alphabet: Vec<u8> = (0..NBACK_LETTERS.len() as u8).collect();
    let positions = stream(rng, &NBACK_CELLS, &pos_targets);
    let letters = if dual {
        stream(rng, &letter_alphabet, &letter_targets)
    } else {
        Vec::new()
    };
    NBackBlock {
        n,
        positions,
        letters,
    }
}

/// An equation like `(a × b) ± c = shown`, true half of the time, with a non-negative
/// result. Wrong results are off by 1 to 3, so the student must actually compute.
fn equation(rng: &mut SplitMix64) -> Equation {
    let multiply = rng.chance(60);
    let (a, b) = if multiply {
        (2 + rng.below(8) as u8, 1 + rng.below(9) as u8)
    } else {
        let b = 1 + rng.below(5) as u8;
        (b * (1 + rng.below(5) as u8), b)
    };
    let mut eq = Equation {
        a,
        b,
        multiply,
        c: 1 + rng.below(9) as i8,
        shown: 0,
    };
    if rng.chance(50) && eq.value() - 2 * i16::from(eq.c) >= 0 {
        eq.c = -eq.c;
    }
    let value = eq.value();
    eq.shown = if rng.chance(50) {
        value
    } else {
        let delta = 1 + rng.below(3) as i16;
        if value - delta >= 0 && rng.chance(50) {
            value - delta
        } else {
            value + delta
        }
    };
    eq
}

/// Grades `answer` against `trial`. `backward` reverses the expected sequence.
pub fn grade(trial: &Trial, answer: &Answer, backward: bool) -> Result<TrialResult, WrongAnswer> {
    match (trial, answer) {
        (Trial::Sequence { items }, Answer::Sequence(given)) => {
            if given.len() > items.len() * 2 + 4 {
                return Err(WrongAnswer);
            }
            let expected: Vec<u8> = if backward {
                items.iter().rev().copied().collect()
            } else {
                items.clone()
            };
            let right = expected.iter().zip(given).filter(|(e, g)| e == g).count();
            let errors = (expected.len().max(given.len()) - right) as u32;
            Ok(TrialResult::simple(
                *given == expected,
                right as f64 / expected.len() as f64,
                errors,
            ))
        }
        (Trial::Pattern { side, cells }, Answer::Pattern(given)) => {
            let area = u16::from(*side) * u16::from(*side);
            if given.iter().any(|c| u16::from(*c) >= area) || given.len() > usize::from(area) {
                return Err(WrongAnswer);
            }
            let mut given = given.clone();
            given.sort_unstable();
            given.dedup();
            let hits = given.iter().filter(|c| cells.contains(c)).count();
            let wrong = given.len() - hits;
            let missed = cells.len() - hits;
            let score = (hits.saturating_sub(wrong)) as f64 / cells.len() as f64;
            Ok(TrialResult::simple(
                wrong == 0 && missed == 0,
                score,
                (wrong + missed) as u32,
            ))
        }
        (Trial::NBack(block), Answer::NBack { position, letter }) => {
            let dual = !block.letters.is_empty();
            if position.len() != block.len() || letter.len() != if dual { block.len() } else { 0 } {
                return Err(WrongAnswer);
            }
            let count = |pressed: &[bool], target: &dyn Fn(usize) -> bool| -> u32 {
                pressed
                    .iter()
                    .enumerate()
                    .filter(|(i, p)| **p != target(*i))
                    .count() as u32
            };
            let pos_errors = count(position, &|i| block.position_target(i));
            let letter_errors = if dual {
                count(letter, &|i| block.letter_target(i))
            } else {
                0
            };
            let decisions = (block.len() - usize::from(block.n)) * if dual { 2 } else { 1 };
            let errors = pos_errors.max(letter_errors);
            let score = 1.0 - f64::from(pos_errors + letter_errors) / decisions as f64;
            Ok(TrialResult::simple(
                errors < NBACK_UP_BELOW,
                score.max(0.0),
                errors,
            ))
        }
        (Trial::OperationSpan { items }, Answer::OperationSpan { judgments, recall }) => {
            if judgments.len() != items.len() || recall.len() > items.len() * 2 + 4 {
                return Err(WrongAnswer);
            }
            let math_correct = items
                .iter()
                .zip(judgments)
                .filter(|(item, j)| **j == Some(item.equation.is_true()))
                .count() as u32;
            let right = items
                .iter()
                .zip(recall)
                .filter(|(item, r)| item.letter == **r)
                .count();
            let errors = (items.len().max(recall.len()) - right) as u32;
            Ok(TrialResult {
                correct: errors == 0,
                score: right as f64 / items.len() as f64,
                errors,
                math_correct,
                judged: items.len() as u32,
            })
        }
        _ => Err(WrongAnswer),
    }
}

/// An n-back block with fewer mistakes than this in every modality raises *n*.
pub const NBACK_UP_BELOW: u32 = 3;
/// An n-back block with more mistakes than this in one modality lowers *n*.
pub const NBACK_DOWN_ABOVE: u32 = 5;

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn sequences_have_the_level_length_and_corsi_has_no_repeats() {
        for level in 2..=9 {
            let Trial::Sequence { items } = generate(GameId::Corsi, 7, 0, level) else {
                panic!("sequence expected")
            };
            assert_eq!(items.len(), usize::from(level));
            let mut sorted = items.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), items.len());
            assert!(items.iter().all(|b| *b < 9));
        }
    }

    #[test]
    fn backward_answers_are_reversed() {
        let trial = Trial::Sequence {
            items: vec![1, 2, 3],
        };
        let fwd = grade(&trial, &Answer::Sequence(vec![1, 2, 3]), false).expect("grades");
        assert!(fwd.correct);
        let bwd = grade(&trial, &Answer::Sequence(vec![3, 2, 1]), true).expect("grades");
        assert!(bwd.correct);
        let partial = grade(&trial, &Answer::Sequence(vec![1, 2]), false).expect("grades");
        assert!(!partial.correct);
        assert_eq!(partial.errors, 1);
        assert!((partial.score - 2.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn patterns_ignore_click_order_and_count_wrong_cells() {
        let trial = Trial::Pattern {
            side: 3,
            cells: vec![0, 4, 8],
        };
        assert!(
            grade(&trial, &Answer::Pattern(vec![8, 0, 4]), false)
                .expect("grades")
                .correct
        );
        let r = grade(&trial, &Answer::Pattern(vec![0, 4, 5]), false).expect("grades");
        assert_eq!((r.correct, r.errors), (false, 2));
        assert_eq!(
            grade(&trial, &Answer::Pattern(vec![9]), false),
            Err(WrongAnswer)
        );
    }

    #[test]
    fn mismatched_answers_are_rejected() {
        let trial = generate(GameId::Matrix, 1, 0, 3);
        assert_eq!(
            grade(&trial, &Answer::Sequence(vec![1]), false),
            Err(WrongAnswer)
        );
    }

    #[test]
    fn perfect_nback_answers_pass() {
        for dual in [false, true] {
            let game = if dual {
                GameId::DualNBack
            } else {
                GameId::NBack
            };
            let Trial::NBack(block) = generate(game, 99, 2, 2) else {
                panic!("n-back expected")
            };
            let position: Vec<bool> = (0..block.len()).map(|i| block.position_target(i)).collect();
            let letter: Vec<bool> = if dual {
                (0..block.len()).map(|i| block.letter_target(i)).collect()
            } else {
                Vec::new()
            };
            let r = grade(
                &Trial::NBack(block.clone()),
                &Answer::NBack { position, letter },
                false,
            )
            .expect("grades");
            assert!(r.correct && r.errors == 0 && (r.score - 1.0).abs() < 1e-9);
            // Never pressing misses every target.
            let silent = Answer::NBack {
                position: vec![false; block.len()],
                letter: if dual {
                    vec![false; block.len()]
                } else {
                    Vec::new()
                },
            };
            let r = grade(&Trial::NBack(block), &silent, false).expect("grades");
            assert_eq!(r.errors, NBACK_TARGETS as u32);
        }
    }

    #[test]
    fn operation_span_grades_recall_and_math_separately() {
        let Trial::OperationSpan { items } = generate(GameId::OperationSpan, 5, 0, 3) else {
            panic!("ospan expected")
        };
        let judgments: Vec<_> = items.iter().map(|i| Some(i.equation.is_true())).collect();
        let recall: Vec<_> = items.iter().map(|i| i.letter).collect();
        let trial = Trial::OperationSpan {
            items: items.clone(),
        };
        let r = grade(
            &trial,
            &Answer::OperationSpan {
                judgments: judgments.clone(),
                recall: recall.clone(),
            },
            false,
        )
        .expect("grades");
        assert!(r.correct);
        assert_eq!((r.math_correct, r.judged), (3, 3));
        let r = grade(
            &trial,
            &Answer::OperationSpan {
                judgments: vec![None; 3],
                recall,
            },
            false,
        )
        .expect("grades");
        assert!(r.correct, "recall decides the level");
        assert_eq!(r.math_correct, 0);
    }

    #[test]
    fn equation_text() {
        let eq = Equation {
            a: 3,
            b: 2,
            multiply: true,
            c: -1,
            shown: 5,
        };
        assert_eq!(eq.text(), "(3 × 2) − 1 = 5");
        assert!(eq.is_true());
    }

    proptest! {
        #[test]
        fn nback_blocks_have_exactly_the_planned_targets(seed: u64, n in 1u8..=9, dual: bool) {
            let game = if dual { GameId::DualNBack } else { GameId::NBack };
            let Trial::NBack(block) = generate(game, seed, 0, n) else { panic!() };
            prop_assert_eq!(block.len(), nback_block_len(n));
            let pos = (0..block.len()).filter(|i| block.position_target(*i)).count();
            prop_assert_eq!(pos, NBACK_TARGETS);
            prop_assert!(block.positions.iter().all(|p| *p != 4 && *p < 9));
            if dual {
                let letters = (0..block.len()).filter(|i| block.letter_target(*i)).count();
                prop_assert_eq!(letters, NBACK_TARGETS);
                let both = (0..block.len())
                    .filter(|i| block.letter_target(*i) && block.position_target(*i))
                    .count();
                prop_assert_eq!(both, 2);
            }
        }

        #[test]
        fn equations_are_well_formed(seed: u64) {
            let Trial::OperationSpan { items } = generate(GameId::OperationSpan, seed, 0, 9) else { panic!() };
            let mut letters: Vec<u8> = items.iter().map(|i| i.letter).collect();
            letters.sort_unstable();
            letters.dedup();
            prop_assert_eq!(letters.len(), 9);
            for item in items {
                let eq = item.equation;
                prop_assert!(eq.value() >= 0 && eq.shown >= 0);
                prop_assert!((eq.shown - eq.value()).abs() <= 3);
                if !eq.multiply { prop_assert_eq!(eq.a % eq.b, 0); }
            }
        }

        #[test]
        fn digit_sequences_avoid_repeats_and_runs(seed: u64, len in 2u8..=14) {
            let Trial::Sequence { items } = generate(GameId::Digits, seed, 0, len) else { panic!() };
            prop_assert_eq!(items.len(), usize::from(len));
            for w in items.windows(2) { prop_assert_ne!(w[0], w[1]); }
            for w in items.windows(3) {
                prop_assert_ne!(i16::from(w[1]) - i16::from(w[0]), i16::from(w[2]) - i16::from(w[1]));
            }
        }

        #[test]
        fn patterns_fit_their_grid(seed: u64, level in 2u8..=24) {
            let Trial::Pattern { side, cells } = generate(GameId::Matrix, seed, 0, level) else { panic!() };
            prop_assert_eq!(cells.len(), usize::from(level));
            prop_assert!(cells.iter().all(|c| u16::from(*c) < u16::from(side) * u16::from(side)));
        }
    }
}
