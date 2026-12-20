//! Engine of the example tool: a ten-question mental arithmetic quiz.
//!
//! This crate is deliberately tiny but shows the rules every engine follows:
//!
//! - **pure**: no UI, no database, no clock — everything comes in as arguments;
//! - **deterministic**: questions come from a seed, so the server can regenerate the
//!   quiz and re-check a student's answers instead of trusting the browser's score.
//!   The generator must give the same numbers in the browser (32-bit WebAssembly) and on
//!   the server (64-bit): `rand`'s `SmallRng` does not, so [`SplitMix64`] is used;
//! - **tested**: unit tests and property tests below.
//!
//! `cargo xtask new-tool <name>` copies this tool as the starting point for a new one.

use serde::{Deserialize, Serialize};

/// Number of questions in a quiz.
pub const QUESTION_COUNT: usize = 10;

/// An arithmetic operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    /// Addition.
    Add,
    /// Subtraction (results are never negative).
    Sub,
    /// Multiplication (times tables up to 10).
    Mul,
}

/// One question, e.g. `7 × 8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    /// Left operand.
    pub a: u32,
    /// Right operand.
    pub b: u32,
    /// Operation.
    pub op: Op,
}

impl Question {
    /// The correct answer.
    pub fn answer(&self) -> u32 {
        match self.op {
            Op::Add => self.a + self.b,
            Op::Sub => self.a - self.b,
            Op::Mul => self.a * self.b,
        }
    }

    /// The question as text, e.g. `"7 × 8"`.
    pub fn text(&self) -> String {
        let symbol = match self.op {
            Op::Add => "+",
            Op::Sub => "−",
            Op::Mul => "×",
        };
        format!("{} {symbol} {}", self.a, self.b)
    }
}

/// A tiny pseudo-random generator (SplitMix64) that gives identical results on every
/// platform. Not for cryptography; perfect for reproducible exercises.
#[derive(Debug, Clone)]
pub struct SplitMix64(u64);

impl SplitMix64 {
    /// Creates a generator from a seed.
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// Next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `low..=high` (slightly biased for huge ranges, irrelevant here).
    pub fn range(&mut self, low: u32, high: u32) -> u32 {
        let span = u64::from(high - low) + 1;
        low + (self.next_u64() % span) as u32
    }
}

/// Generates the quiz for a seed. The same seed always gives the same questions, on
/// every platform.
pub fn generate_quiz(seed: u64) -> Vec<Question> {
    let mut rng = SplitMix64::new(seed);
    (0..QUESTION_COUNT)
        .map(|_| match rng.range(0, 2) {
            0 => Question {
                a: rng.range(2, 49),
                b: rng.range(2, 49),
                op: Op::Add,
            },
            1 => {
                let a = rng.range(10, 99);
                Question {
                    a,
                    b: rng.range(1, a),
                    op: Op::Sub,
                }
            }
            _ => Question {
                a: rng.range(2, 10),
                b: rng.range(2, 10),
                op: Op::Mul,
            },
        })
        .collect()
}

/// Number of correct answers. Missing answers (`None`) count as wrong; extra answers are
/// ignored.
pub fn score(questions: &[Question], answers: &[Option<u32>]) -> usize {
    questions
        .iter()
        .zip(answers)
        .filter(|(q, a)| **a == Some(q.answer()))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn same_seed_same_quiz() {
        assert_eq!(generate_quiz(42), generate_quiz(42));
        assert_ne!(generate_quiz(42), generate_quiz(43));
        assert_eq!(generate_quiz(1).len(), QUESTION_COUNT);
    }

    #[test]
    fn generator_output_is_pinned() {
        // If this changes, saved seeds would replay different quizzes: never change it.
        let mut rng = SplitMix64::new(1234567);
        assert_eq!(rng.next_u64(), 6_457_827_717_110_365_317);
        assert_eq!(rng.next_u64(), 3_203_168_211_198_807_973);
    }

    #[test]
    fn answers_and_text() {
        let q = Question {
            a: 7,
            b: 8,
            op: Op::Mul,
        };
        assert_eq!((q.answer(), q.text()), (56, "7 × 8".to_string()));
        assert_eq!(
            Question {
                a: 9,
                b: 4,
                op: Op::Sub
            }
            .answer(),
            5
        );
    }

    #[test]
    fn scoring_counts_correct_answers_only() {
        let quiz = generate_quiz(3);
        let perfect: Vec<_> = quiz.iter().map(|q| Some(q.answer())).collect();
        assert_eq!(score(&quiz, &perfect), QUESTION_COUNT);
        assert_eq!(score(&quiz, &[]), 0);
        let mut one_wrong = perfect.clone();
        one_wrong[0] = one_wrong[0].map(|a| a + 1);
        one_wrong[1] = None;
        assert_eq!(score(&quiz, &one_wrong), QUESTION_COUNT - 2);
    }

    proptest! {
        #[test]
        fn subtractions_never_go_negative(seed: u64) {
            for q in generate_quiz(seed) {
                if q.op == Op::Sub { prop_assert!(q.a >= q.b); }
            }
        }
    }
}
