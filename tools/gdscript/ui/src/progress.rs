//! A student's progress in the course, computed from their attempts.

use crate::records::Attempt;
use jt_gdscript_engine::{LESSONS, Lesson};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A student's history with one exercise.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ExerciseStats {
    /// Checks done.
    pub attempts: u32,
    /// Failed checks before the first success (all failures if not passed yet).
    pub failures: u32,
    /// Whether it passed at least once.
    pub passed: bool,
    /// When it first passed.
    pub passed_at: Option<i64>,
    /// The code of the latest check.
    pub last_code: String,
    /// When it was last checked.
    pub last_at: i64,
}

impl ExerciseStats {
    /// Adds one check.
    pub fn record(&mut self, passed: bool, code: String, at: i64) {
        self.attempts += 1;
        if passed && !self.passed {
            self.passed = true;
            self.passed_at = Some(at);
        }
        if !passed && !self.passed {
            self.failures += 1;
        }
        self.last_code = code;
        self.last_at = at;
    }
}

/// A student's progress: one entry per exercise attempted.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StudentProgress {
    /// Exercise id → history.
    pub exercises: BTreeMap<String, ExerciseStats>,
}

impl StudentProgress {
    /// Builds the progress from attempts, oldest first.
    pub fn from_attempts(attempts: &[Attempt]) -> Self {
        let mut p = Self::default();
        for a in attempts {
            p.exercises.entry(a.exercise.clone()).or_default().record(
                a.passed,
                a.code.clone(),
                a.at,
            );
        }
        p
    }

    /// The history of an exercise, if attempted.
    pub fn get(&self, exercise: &str) -> Option<&ExerciseStats> {
        self.exercises.get(exercise)
    }

    /// Whether an exercise passed.
    pub fn passed(&self, exercise: &str) -> bool {
        self.get(exercise).is_some_and(|s| s.passed)
    }

    /// Exercises of `lesson` passed, and its number of exercises.
    pub fn lesson_score(&self, lesson: &Lesson) -> (usize, usize) {
        let done = lesson
            .exercises
            .iter()
            .filter(|e| self.passed(e.id))
            .count();
        (done, lesson.exercises.len())
    }

    /// Exercises of the course passed (exercises removed from the course do not count).
    pub fn passed_count(&self) -> usize {
        LESSONS.iter().map(|l| self.lesson_score(l).0).sum()
    }

    /// Share of the course passed, 0.0-1.0.
    pub fn completion(&self) -> f32 {
        let total = jt_gdscript_engine::course::exercise_count().max(1);
        self.passed_count() as f32 / total as f32
    }

    /// Index of the first lesson with an exercise not passed yet (the last one if all
    /// passed).
    pub fn current_lesson(&self) -> usize {
        LESSONS
            .iter()
            .position(|l| {
                let (done, total) = self.lesson_score(l);
                done < total
            })
            .unwrap_or(LESSONS.len().saturating_sub(1))
    }

    /// Unix time of the latest check.
    pub fn last_at(&self) -> Option<i64> {
        self.exercises.values().map(|s| s.last_at).max()
    }

    /// Total number of checks.
    pub fn attempts(&self) -> u32 {
        self.exercises.values().map(|s| s.attempts).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt(exercise: &str, passed: bool, at: i64) -> Attempt {
        Attempt {
            exercise: exercise.into(),
            passed,
            code: format!("code {at}"),
            at,
        }
    }

    #[test]
    fn counts_failures_until_the_first_success() {
        let p = StudentProgress::from_attempts(&[
            attempt("hello", false, 1),
            attempt("hello", false, 2),
            attempt("hello", true, 3),
            attempt("hello", false, 4),
            attempt("two-lines", false, 5),
        ]);
        let hello = p.get("hello").expect("attempted");
        assert_eq!((hello.attempts, hello.failures), (4, 2));
        assert!(hello.passed);
        assert_eq!(hello.passed_at, Some(3));
        assert_eq!(hello.last_code, "code 4");
        assert_eq!(p.lesson_score(&LESSONS[0]), (1, 2));
        assert_eq!(p.passed_count(), 1);
        assert_eq!(p.current_lesson(), 0);
        assert_eq!(p.last_at(), Some(5));
        assert_eq!(p.attempts(), 5);
    }

    #[test]
    fn current_lesson_moves_on() {
        let p = StudentProgress::from_attempts(&[
            attempt("hello", true, 1),
            attempt("two-lines", true, 2),
        ]);
        assert_eq!(p.current_lesson(), 1);
        assert!(p.completion() > 0.0);
    }
}
