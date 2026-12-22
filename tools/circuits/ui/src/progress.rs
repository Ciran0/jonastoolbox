//! A student's progress in the levels, computed from their attempts.

use crate::records::Attempt;
use jt_circuits_engine::{Circuit, LEVELS, Level};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A student's history with one level.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LevelStats {
    /// Checks done.
    pub attempts: u32,
    /// Failed checks before the first success (all of them if not solved yet).
    pub failures: u32,
    /// Smallest correct design, in NAND gates; `None`: not solved.
    pub best: Option<u32>,
    /// The design of the latest check (left out of the class table, where it would weigh
    /// a lot).
    pub circuit: Option<Circuit>,
    /// Unix time of the latest check.
    pub last_at: i64,
}

impl LevelStats {
    /// Adds one check.
    pub fn record(&mut self, solved: bool, nands: u32, circuit: Circuit, at: i64) {
        self.attempts += 1;
        if solved {
            self.best = Some(self.best.map_or(nands, |b| b.min(nands)));
        } else if self.best.is_none() {
            self.failures += 1;
        }
        self.circuit = Some(circuit);
        self.last_at = at;
    }
}

/// A student's progress: one entry per level attempted.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StudentProgress {
    /// Level id → history.
    pub levels: BTreeMap<String, LevelStats>,
}

impl StudentProgress {
    /// Builds the progress from attempts, oldest first.
    pub fn from_attempts(attempts: &[Attempt]) -> Self {
        let mut p = Self::default();
        for a in attempts {
            p.levels.entry(a.level.clone()).or_default().record(
                a.solved,
                a.nands,
                a.circuit.clone(),
                a.at,
            );
        }
        p
    }

    /// The same without the designs.
    pub fn without_circuits(mut self) -> Self {
        for s in self.levels.values_mut() {
            s.circuit = None;
        }
        self
    }

    /// The history of a level, if attempted.
    pub fn get(&self, level: &str) -> Option<&LevelStats> {
        self.levels.get(level)
    }

    /// Whether a level is solved.
    pub fn solved(&self, level: &str) -> bool {
        self.get(level).is_some_and(|s| s.best.is_some())
    }

    /// Whether a level is solved with a design as small as the reference.
    pub fn starred(&self, level: &Level) -> bool {
        self.get(level.id)
            .and_then(|s| s.best)
            .is_some_and(|b| b <= level.target())
    }

    /// Levels solved (levels removed from the course do not count).
    pub fn solved_count(&self) -> usize {
        LEVELS.iter().filter(|l| self.solved(l.id)).count()
    }

    /// Levels with the star.
    pub fn star_count(&self) -> usize {
        LEVELS.iter().filter(|l| self.starred(l)).count()
    }

    /// Share of the levels solved, 0.0-1.0.
    pub fn completion(&self) -> f32 {
        self.solved_count() as f32 / LEVELS.len().max(1) as f32
    }

    /// Index of the first level not solved yet (the last one if all are).
    pub fn current(&self) -> usize {
        LEVELS
            .iter()
            .position(|l| !self.solved(l.id))
            .unwrap_or(LEVELS.len().saturating_sub(1))
    }

    /// Total number of checks.
    pub fn attempts(&self) -> u32 {
        self.levels.values().map(|s| s.attempts).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt(level: &str, solved: bool, nands: u32) -> Attempt {
        Attempt {
            level: level.into(),
            solved,
            nands,
            circuit: Circuit::default(),
            at: 1,
        }
    }

    #[test]
    fn keeps_the_best_size_and_the_failures_before_success() {
        let p = StudentProgress::from_attempts(&[
            attempt("wire", true, 0),
            attempt("xor", false, 3),
            attempt("xor", true, 6),
            attempt("xor", true, 4),
            attempt("xor", false, 2),
            attempt("xor", true, 8),
        ]);
        let xor = p.get("xor").expect("attempted");
        assert_eq!((xor.attempts, xor.failures, xor.best), (5, 1, Some(4)));
        let (_, level) = jt_circuits_engine::levels::level("xor").expect("exists");
        assert!(p.starred(level));
        assert_eq!((p.solved_count(), p.star_count(), p.current()), (2, 2, 1));
        assert!(
            p.without_circuits()
                .get("xor")
                .expect("kept")
                .circuit
                .is_none()
        );
    }
}
