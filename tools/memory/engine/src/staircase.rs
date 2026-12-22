//! Adaptive difficulty: the rules that raise or lower the level after each trial.
//!
//! Training studies keep the task at the limit of each person's capacity (Klingberg et al.,
//! 2005; Jaeggi et al., 2008); a task that is too easy trains nothing and one that is too
//! hard discourages. Two rules are used:
//!
//! - **span-like games** (digits, Corsi, matrix, operation span): two correct trials in a
//!   row at a level → one item more; two failures in a row → one item less. This "2-up /
//!   2-down" staircase converges where the student succeeds about half the time, the usual
//!   definition of a span;
//! - **n-back**: after each block of 20 + *n* steps, fewer than 3 mistakes in every
//!   modality → *n* + 1; more than 5 in one modality → *n* − 1; otherwise *n* stays
//!   (Jaeggi et al., 2008).

use crate::games::GameId;
use crate::trials::{NBACK_DOWN_ABOVE, NBACK_UP_BELOW, TrialResult};

/// The level of a game and the streaks that move it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Staircase {
    game: GameId,
    level: u8,
    successes: u8,
    failures: u8,
}

impl Staircase {
    /// Starts `game` at `level` (clamped to the game's range).
    pub fn new(game: GameId, level: u8) -> Self {
        Self {
            game,
            level: level.clamp(game.min_level(), game.max_level()),
            successes: 0,
            failures: 0,
        }
    }

    /// The current level.
    pub fn level(&self) -> u8 {
        self.level
    }

    /// Updates the level after a graded trial and returns the new level.
    pub fn update(&mut self, result: &TrialResult) -> u8 {
        let (min, max) = (self.game.min_level(), self.game.max_level());
        if self.game.is_nback() {
            if result.errors < NBACK_UP_BELOW {
                self.level = (self.level + 1).min(max);
            } else if result.errors > NBACK_DOWN_ABOVE {
                self.level = self.level.saturating_sub(1).max(min);
            }
            return self.level;
        }
        if result.correct {
            self.failures = 0;
            self.successes += 1;
            if self.successes >= 2 {
                self.successes = 0;
                self.level = (self.level + 1).min(max);
            }
        } else {
            self.successes = 0;
            self.failures += 1;
            if self.failures >= 2 {
                self.failures = 0;
                self.level = self.level.saturating_sub(1).max(min);
            }
        }
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(correct: bool, errors: u32) -> TrialResult {
        TrialResult {
            correct,
            score: 0.0,
            errors,
            math_correct: 0,
            judged: 0,
        }
    }

    #[test]
    fn spans_go_up_after_two_successes_and_down_after_two_failures() {
        let mut s = Staircase::new(GameId::Digits, 4);
        assert_eq!(s.update(&result(true, 0)), 4);
        assert_eq!(s.update(&result(true, 0)), 5);
        assert_eq!(s.update(&result(false, 1)), 5);
        assert_eq!(
            s.update(&result(true, 0)),
            5,
            "a success resets the failure streak"
        );
        assert_eq!(s.update(&result(false, 1)), 5);
        assert_eq!(s.update(&result(false, 1)), 4);
    }

    #[test]
    fn levels_stay_in_range() {
        let mut s = Staircase::new(GameId::Corsi, 99);
        assert_eq!(s.level(), 9);
        s.update(&result(true, 0));
        assert_eq!(s.update(&result(true, 0)), 9);
        let mut s = Staircase::new(GameId::Digits, 2);
        s.update(&result(false, 2));
        assert_eq!(s.update(&result(false, 2)), 2);
    }

    #[test]
    fn nback_follows_jaeggi_rule() {
        let mut s = Staircase::new(GameId::DualNBack, 2);
        assert_eq!(s.update(&result(true, 2)), 3);
        assert_eq!(s.update(&result(false, 4)), 3);
        assert_eq!(s.update(&result(false, 5)), 3);
        assert_eq!(s.update(&result(false, 6)), 2);
        let mut s = Staircase::new(GameId::NBack, 1);
        assert_eq!(s.update(&result(false, 9)), 1);
    }
}
