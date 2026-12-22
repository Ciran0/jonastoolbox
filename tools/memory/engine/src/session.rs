//! A play session: trials at an adaptive level, then a summary.
//!
//! The browser drives a [`Session`] live. When the session is saved, the server calls
//! [`replay`] with the same seed and the student's answers: it regenerates every trial,
//! grades every answer and recomputes the levels, so a tampered score cannot be saved.

use crate::games::GameId;
use crate::staircase::Staircase;
use crate::trials::{Answer, Trial, TrialResult, WrongAnswer, generate, grade};
use serde::{Deserialize, Serialize};

/// Most trials (or n-back blocks) a session may have; longer submissions are rejected.
pub const MAX_TRIALS: usize = 30;

/// The level a student starts a game at: where their last session ended, or the game's
/// first level.
pub fn start_level(game: GameId, previous_final: Option<u8>) -> u8 {
    previous_final
        .unwrap_or_else(|| game.first_level())
        .clamp(game.min_level(), game.max_level())
}

/// A session in progress.
#[derive(Debug, Clone)]
pub struct Session {
    game: GameId,
    seed: u64,
    start_level: u8,
    staircase: Staircase,
    results: Vec<(u8, TrialResult)>,
}

impl Session {
    /// Starts a session of `game` from `seed` at `start_level`.
    pub fn new(game: GameId, seed: u64, start_level: u8) -> Self {
        let staircase = Staircase::new(game, start_level);
        Self {
            game,
            seed,
            start_level: staircase.level(),
            staircase,
            results: Vec::new(),
        }
    }

    /// The game.
    pub fn game(&self) -> GameId {
        self.game
    }

    /// The current level (of the next trial).
    pub fn level(&self) -> u8 {
        self.staircase.level()
    }

    /// Number of trials answered so far.
    pub fn answered(&self) -> usize {
        self.results.len()
    }

    /// The next trial to show.
    pub fn trial(&self) -> Trial {
        generate(self.game, self.seed, self.results.len(), self.level())
    }

    /// Grades the answer to the current trial and moves the level.
    pub fn submit(&mut self, answer: &Answer) -> Result<TrialResult, WrongAnswer> {
        let level = self.level();
        let result = grade(&self.trial(), answer, self.game.is_backward())?;
        self.staircase.update(&result);
        self.results.push((level, result));
        Ok(result)
    }

    /// Summary of the trials answered so far.
    pub fn result(&self) -> SessionResult {
        let trials = self.results.len();
        let correct = self.results.iter().filter(|(_, r)| r.correct).count();
        let accuracy = if trials == 0 {
            0.0
        } else {
            self.results.iter().map(|(_, r)| r.score).sum::<f64>() / trials as f64
        };
        let judged: u32 = self.results.iter().map(|(_, r)| r.judged).sum();
        let math: u32 = self.results.iter().map(|(_, r)| r.math_correct).sum();
        SessionResult {
            start_level: self.start_level,
            final_level: self.level(),
            best_level: self
                .results
                .iter()
                .filter(|(_, r)| r.correct)
                .map(|(level, _)| *level)
                .max()
                .unwrap_or(0),
            trials: trials as u32,
            correct: correct as u32,
            accuracy,
            math_accuracy: (judged > 0).then(|| f64::from(math) / f64::from(judged)),
        }
    }
}

/// The summary of a session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionResult {
    /// Level of the first trial.
    pub start_level: u8,
    /// Level the next session starts at.
    pub final_level: u8,
    /// Highest level of a passed trial (0: none passed). This is the student's "span".
    pub best_level: u8,
    /// Trials (n-back: blocks) played.
    pub trials: u32,
    /// Trials passed.
    pub correct: u32,
    /// Mean partial credit, between 0.0 and 1.0.
    pub accuracy: f64,
    /// Operation span only: share of equations judged correctly. Below 85 % the student is
    /// probably neglecting the equations to rehearse the letters (Unsworth et al., 2005).
    pub math_accuracy: Option<f64>,
}

/// Why a submitted session was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayError {
    /// No answers, or more than [`MAX_TRIALS`].
    BadLength,
    /// Answer `n` does not fit its trial (wrong kind or impossible values).
    WrongAnswer(usize),
}

/// Recomputes a session from its seed, start level and answers.
pub fn replay(
    game: GameId,
    seed: u64,
    start_level: u8,
    answers: &[Answer],
) -> Result<SessionResult, ReplayError> {
    if answers.is_empty() || answers.len() > MAX_TRIALS {
        return Err(ReplayError::BadLength);
    }
    let mut session = Session::new(game, seed, start_level);
    for (i, answer) in answers.iter().enumerate() {
        session
            .submit(answer)
            .map_err(|_| ReplayError::WrongAnswer(i))?;
    }
    Ok(session.result())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The answer a perfect student would give.
    fn perfect(game: GameId, trial: &Trial) -> Answer {
        match trial {
            Trial::Sequence { items } => Answer::Sequence(if game.is_backward() {
                items.iter().rev().copied().collect()
            } else {
                items.clone()
            }),
            Trial::Pattern { cells, .. } => Answer::Pattern(cells.clone()),
            Trial::NBack(b) => Answer::NBack {
                position: (0..b.len()).map(|i| b.position_target(i)).collect(),
                letter: if b.letters.is_empty() {
                    Vec::new()
                } else {
                    (0..b.len()).map(|i| b.letter_target(i)).collect()
                },
            },
            Trial::OperationSpan { items } => Answer::OperationSpan {
                judgments: items.iter().map(|i| Some(i.equation.is_true())).collect(),
                recall: items.iter().map(|i| i.letter).collect(),
            },
        }
    }

    #[test]
    fn a_perfect_student_climbs_and_replay_agrees() {
        for game in GameId::ALL {
            let mut live = Session::new(game, 2024, start_level(game, None));
            let mut answers = Vec::new();
            for _ in 0..6 {
                let a = perfect(game, &live.trial());
                live.submit(&a).expect("fits");
                answers.push(a);
            }
            let r = live.result();
            assert!(r.final_level > r.start_level, "{game:?} should get harder");
            assert_eq!(r.correct, 6);
            assert!((r.accuracy - 1.0).abs() < 1e-9);
            assert_eq!(replay(game, 2024, r.start_level, &answers), Ok(r));
        }
    }

    #[test]
    fn replay_with_another_seed_does_not_match() {
        let game = GameId::Digits;
        let mut live = Session::new(game, 1, 4);
        let a = perfect(game, &live.trial());
        live.submit(&a).expect("fits");
        let other = replay(game, 2, 4, &[a]).expect("replays");
        assert_eq!(other.correct, 0);
    }

    #[test]
    fn bad_submissions_are_rejected() {
        assert_eq!(
            replay(GameId::Digits, 1, 3, &[]),
            Err(ReplayError::BadLength)
        );
        let many = vec![Answer::Sequence(vec![1]); MAX_TRIALS + 1];
        assert_eq!(
            replay(GameId::Digits, 1, 3, &many),
            Err(ReplayError::BadLength)
        );
        assert_eq!(
            replay(GameId::Matrix, 1, 3, &[Answer::Sequence(vec![1])]),
            Err(ReplayError::WrongAnswer(0))
        );
    }

    #[test]
    fn math_accuracy_only_for_operation_span() {
        let mut s = Session::new(GameId::OperationSpan, 3, 2);
        let a = perfect(GameId::OperationSpan, &s.trial());
        s.submit(&a).expect("fits");
        assert_eq!(s.result().math_accuracy, Some(1.0));
        assert_eq!(
            Session::new(GameId::Digits, 3, 2).result().math_accuracy,
            None
        );
    }

    #[test]
    fn start_level_resumes_where_the_last_session_ended() {
        assert_eq!(start_level(GameId::Digits, None), 3);
        assert_eq!(start_level(GameId::Digits, Some(7)), 7);
        assert_eq!(start_level(GameId::Corsi, Some(40)), 9);
        assert_eq!(start_level(GameId::NBack, Some(0)), 1);
    }
}
