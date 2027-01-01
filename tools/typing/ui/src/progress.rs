//! A student's progress through the course, computed from their attempts.
//!
//! Shared by the student's lesson list (stars, unlocked lessons), the teacher's class table
//! and the progress grid summary, so all three always agree.

use crate::records::{Attempt, TestEntry, attempts, speed_tests};
use jt_tool_api::ActivityRecord;
use jt_typing_engine::LESSONS;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How many recent attempts the "current level" averages use.
pub const RECENT: usize = 10;

/// Best results in one lesson.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LessonBest {
    /// Most stars earned (0 = never passed).
    pub stars: u8,
    /// Best words per minute.
    pub wpm: f64,
    /// Best accuracy.
    pub accuracy: f64,
    /// Number of attempts.
    pub attempts: u32,
}

/// Speed tests in figures.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct TestSummary {
    /// Tests finished.
    pub count: u32,
    /// Best words per minute.
    pub best_wpm: f64,
    /// Mean WPM of the last [`RECENT`] tests.
    pub recent_wpm: f64,
    /// Mean accuracy of the last [`RECENT`] tests.
    pub recent_accuracy: f64,
}

/// Everything known about one student's typing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StudentProgress {
    /// Number of lessons passed (at least one star).
    pub passed: usize,
    /// Id of the first lesson, in course order, not passed yet (`None`: course finished).
    pub current: Option<String>,
    /// Best results per lesson id.
    pub lessons: BTreeMap<String, LessonBest>,
    /// Mean WPM of the last [`RECENT`] attempts.
    pub recent_wpm: Option<f64>,
    /// Mean accuracy of the last [`RECENT`] attempts.
    pub recent_accuracy: Option<f64>,
    /// Best WPM in any lesson passed.
    pub best_wpm: Option<f64>,
    /// Total typing time in milliseconds.
    pub practice_ms: u64,
    /// Number of attempts.
    pub attempts: u32,
    /// Unix time of the last attempt.
    pub last_at: Option<i64>,
    /// All-time mistakes per expected character (for the "keys to work on" view).
    pub missed: BTreeMap<char, u32>,
    /// The speed tests (`None`: never done one).
    pub tests: Option<TestSummary>,
}

impl StudentProgress {
    /// Builds the progress from all the records of a student, oldest first.
    pub fn from_records(records: &[ActivityRecord]) -> Self {
        let mut p = Self::from_attempts(&attempts(records));
        p.add_tests(&speed_tests(records));
        p
    }

    /// Adds the speed tests. They count as practice, never as progress in the course.
    fn add_tests(&mut self, tests: &[TestEntry]) {
        for t in tests {
            self.practice_ms += u64::from(t.duration_ms);
            self.last_at = self.last_at.max(Some(t.at));
            for (ch, n) in &t.errors_by_char {
                *self.missed.entry(*ch).or_default() += n;
            }
        }
        let recent = &tests[tests.len().saturating_sub(RECENT)..];
        if !recent.is_empty() {
            let mean =
                |f: fn(&TestEntry) -> f64| recent.iter().map(f).sum::<f64>() / recent.len() as f64;
            self.tests = Some(TestSummary {
                count: tests.len() as u32,
                best_wpm: tests.iter().map(|t| t.wpm).fold(0.0, f64::max),
                recent_wpm: mean(|t| t.wpm),
                recent_accuracy: mean(|t| t.accuracy),
            });
        }
    }

    /// Builds the progress from attempts, oldest first. Attempts on lessons that no longer
    /// exist still count as practice time but not as progress.
    pub fn from_attempts(attempts: &[Attempt]) -> Self {
        let mut p = StudentProgress::default();
        for a in attempts {
            p.attempts += 1;
            p.practice_ms += u64::from(a.duration_ms);
            p.last_at = Some(a.at);
            for (ch, n) in &a.errors_by_char {
                *p.missed.entry(*ch).or_default() += n;
            }
            if jt_typing_engine::lesson(&a.lesson).is_none() {
                continue;
            }
            let best = p.lessons.entry(a.lesson.clone()).or_default();
            best.attempts += 1;
            best.stars = best.stars.max(a.stars);
            best.wpm = best.wpm.max(a.wpm);
            best.accuracy = best.accuracy.max(a.accuracy);
            if a.stars > 0 {
                p.best_wpm = Some(p.best_wpm.map_or(a.wpm, |b: f64| b.max(a.wpm)));
            }
        }
        let recent = &attempts[attempts.len().saturating_sub(RECENT)..];
        if !recent.is_empty() {
            let n = recent.len() as f64;
            p.recent_wpm = Some(recent.iter().map(|a| a.wpm).sum::<f64>() / n);
            p.recent_accuracy = Some(recent.iter().map(|a| a.accuracy).sum::<f64>() / n);
        }
        p.passed = LESSONS.iter().filter(|l| p.stars(l.id) > 0).count();
        p.current = LESSONS
            .iter()
            .find(|l| p.stars(l.id) == 0)
            .map(|l| l.id.to_string());
        p
    }

    /// Stars earned in a lesson (0 if never passed).
    pub fn stars(&self, lesson: &str) -> u8 {
        self.lessons.get(lesson).map_or(0, |b| b.stars)
    }

    /// Whether the lesson at `index` in the course may be started: the first one always,
    /// the others once the previous lesson is passed.
    pub fn is_unlocked(&self, index: usize) -> bool {
        index == 0
            || LESSONS
                .get(index - 1)
                .is_some_and(|prev| self.stars(prev.id) > 0)
    }

    /// Position (1-based) of the current lesson, or `LESSONS.len()` when finished.
    pub fn current_number(&self) -> usize {
        self.current
            .as_deref()
            .and_then(jt_typing_engine::lesson_index)
            .map_or(LESSONS.len(), |i| i + 1)
    }

    /// The characters missed most often, most missed first.
    pub fn most_missed(&self, n: usize) -> Vec<(char, u32)> {
        let mut v: Vec<_> = self.missed.iter().map(|(c, n)| (*c, *n)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt(lesson: &str, stars: u8, wpm: f64, accuracy: f64, at: i64) -> Attempt {
        Attempt {
            lesson: lesson.into(),
            wpm,
            accuracy,
            stars,
            duration_ms: 30_000,
            errors_by_char: [('k', 2)].into_iter().collect(),
            at,
        }
    }

    #[test]
    fn empty_history() {
        let p = StudentProgress::from_attempts(&[]);
        assert_eq!(p.passed, 0);
        assert_eq!(p.current.as_deref(), Some(LESSONS[0].id));
        assert!(p.is_unlocked(0) && !p.is_unlocked(1));
        assert_eq!(p.recent_wpm, None);
        assert_eq!(p.current_number(), 1);
    }

    #[test]
    fn progress_follows_passed_lessons() {
        let p = StudentProgress::from_attempts(&[
            attempt("fj", 0, 5.0, 0.7, 1),
            attempt("fj", 2, 9.0, 0.96, 2),
            attempt("dk", 1, 7.0, 0.9, 3),
            attempt("retired-lesson", 3, 50.0, 1.0, 4),
        ]);
        assert_eq!(p.passed, 2);
        assert_eq!(p.current.as_deref(), Some("sl"));
        assert_eq!(p.current_number(), 3);
        assert!(p.is_unlocked(2) && !p.is_unlocked(3));
        assert_eq!(p.stars("fj"), 2);
        assert_eq!(p.lessons["fj"].attempts, 2);
        assert_eq!(
            p.best_wpm,
            Some(9.0),
            "failed attempts and retired lessons don't count"
        );
        assert_eq!(p.attempts, 4);
        assert_eq!(p.practice_ms, 120_000);
        assert_eq!(p.last_at, Some(4));
        assert_eq!(p.most_missed(1), vec![('k', 8)]);
        let mean = (5.0 + 9.0 + 7.0 + 50.0) / 4.0;
        assert!((p.recent_wpm.unwrap_or_default() - mean).abs() < 1e-9);
    }

    #[test]
    fn speed_tests_are_practice_not_progress() {
        let record = |wpm: f64, at| {
            crate::records::tests::speed_record(
                serde_json::json!({
                    "v": "1", "mode": { "time": 30 }, "wpm": wpm, "raw_wpm": wpm,
                    "accuracy": 0.9, "errors": 2, "duration_ms": 30_000,
                    "errors_by_char": { "k": 2 }
                }),
                at,
            )
        };
        let p = StudentProgress::from_records(&[record(20.0, 5), record(30.0, 9)]);
        let t = p.tests.expect("two tests");
        assert_eq!((t.count, t.best_wpm, t.recent_wpm), (2, 30.0, 25.0));
        assert_eq!((p.passed, p.attempts, p.recent_wpm), (0, 0, None));
        assert_eq!((p.practice_ms, p.last_at), (60_000, Some(9)));
        assert_eq!(p.most_missed(1), vec![('k', 4)]);
    }

    #[test]
    fn finishing_every_lesson() {
        let all: Vec<_> = LESSONS
            .iter()
            .enumerate()
            .map(|(i, l)| attempt(l.id, 1, 10.0, 0.9, i as i64))
            .collect();
        let p = StudentProgress::from_attempts(&all);
        assert_eq!(p.passed, LESSONS.len());
        assert_eq!(p.current, None);
        assert_eq!(p.current_number(), LESSONS.len());
    }
}
