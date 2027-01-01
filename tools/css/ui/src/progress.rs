//! A student's progress in the lessons and the battles, computed from their records.

use crate::records::{BATTLE_PLAYED, BattlePlayed, EXERCISE_CHECKED, ExerciseChecked};
use jt_css_engine::check::Score;
use jt_css_engine::course::{LESSONS, Lesson, exercise_count};
use jt_tool_api::ActivityRecord;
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
    /// The code of the latest check.
    pub last_code: String,
    /// When it was last checked.
    pub last_at: i64,
}

impl ExerciseStats {
    /// Adds one check.
    pub fn record(&mut self, passed: bool, code: String, at: i64) {
        self.attempts += 1;
        if !passed && !self.passed {
            self.failures += 1;
        }
        self.passed |= passed;
        self.last_code = code;
        self.last_at = at;
    }
}

/// A student's history with one battle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BattleStats {
    /// Submissions.
    pub attempts: u32,
    /// The best score.
    pub best: Score,
    /// The code of the best score.
    pub best_code: String,
    /// The code of the latest submission.
    pub last_code: String,
    /// When it was last submitted.
    pub last_at: i64,
}

/// Whether a score beats another: more stars, then closer, then shorter.
pub fn better(a: &Score, b: &Score) -> bool {
    a.stars > b.stars
        || (a.stars == b.stars
            && if a.stars >= 2 {
                a.chars < b.chars
            } else {
                a.similarity > b.similarity
            })
}

/// A student's progress: one entry per exercise and battle attempted.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StudentProgress {
    /// Exercise id → history.
    pub exercises: BTreeMap<String, ExerciseStats>,
    /// Battle id → history.
    pub battles: BTreeMap<String, BattleStats>,
}

impl StudentProgress {
    /// Builds the progress from records, oldest first (unreadable ones are skipped).
    pub fn from_records(records: &[ActivityRecord]) -> Self {
        let mut p = Self::default();
        for r in records {
            match r.kind.as_str() {
                EXERCISE_CHECKED => {
                    if let Ok(ExerciseChecked::V1 {
                        exercise,
                        passed,
                        code,
                    }) = serde_json::from_value(r.payload.clone())
                    {
                        p.add_exercise(&exercise, passed, code, r.created_at);
                    }
                }
                BATTLE_PLAYED => {
                    if let Ok(BattlePlayed::V1 {
                        battle,
                        similarity,
                        chars,
                        stars,
                        code,
                    }) = serde_json::from_value(r.payload.clone())
                    {
                        let score = Score {
                            similarity,
                            chars,
                            stars,
                        };
                        p.add_battle(&battle, score, code, r.created_at);
                    }
                }
                _ => {}
            }
        }
        p
    }

    /// Adds one check of an exercise.
    pub fn add_exercise(&mut self, id: &str, passed: bool, code: String, at: i64) {
        self.exercises
            .entry(id.to_string())
            .or_default()
            .record(passed, code, at);
    }

    /// Adds one submission of a battle.
    pub fn add_battle(&mut self, id: &str, score: Score, code: String, at: i64) {
        let s = self
            .battles
            .entry(id.to_string())
            .or_insert_with(|| BattleStats {
                attempts: 0,
                best: score,
                best_code: code.clone(),
                last_code: String::new(),
                last_at: at,
            });
        s.attempts += 1;
        if better(&score, &s.best) {
            s.best = score;
            s.best_code.clone_from(&code);
        }
        s.last_code = code;
        s.last_at = at;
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
        let done = lesson.exercises.iter().filter(|e| self.passed(e.id));
        (done.count(), lesson.exercises.len())
    }

    /// Exercises of the course passed (exercises removed from the course do not count).
    pub fn passed_count(&self) -> usize {
        LESSONS.iter().map(|l| self.lesson_score(l).0).sum()
    }

    /// Share of the exercises passed, 0.0-1.0. Battles do not count: a teacher may keep
    /// them closed.
    pub fn completion(&self) -> f32 {
        self.passed_count() as f32 / exercise_count().max(1) as f32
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

    /// Stars won in the battles.
    pub fn stars(&self) -> u32 {
        self.battles.values().map(|b| u32::from(b.best.stars)).sum()
    }

    /// Unix time of the latest check or submission.
    pub fn last_at(&self) -> Option<i64> {
        let exercises = self.exercises.values().map(|s| s.last_at);
        exercises
            .chain(self.battles.values().map(|b| b.last_at))
            .max()
    }

    /// Total number of checks and submissions.
    pub fn attempts(&self) -> u32 {
        let exercises = self.exercises.values().map(|s| s.attempts);
        exercises
            .chain(self.battles.values().map(|b| b.attempts))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_failures_until_the_first_success() {
        let mut p = StudentProgress::default();
        for (ok, at) in [(false, 1), (false, 2), (true, 3), (false, 4)] {
            p.add_exercise("first-page", ok, format!("code {at}"), at);
        }
        let s = p.get("first-page").expect("attempted");
        assert_eq!((s.attempts, s.failures, s.passed), (4, 2, true));
        assert_eq!(s.last_code, "code 4");
        assert_eq!(p.lesson_score(&LESSONS[0]), (1, 2));
        assert_eq!(p.current_lesson(), 0);
        p.add_exercise("close-tags", true, String::new(), 5);
        assert_eq!((p.current_lesson(), p.passed_count()), (1, 2));
        assert_eq!((p.last_at(), p.attempts()), (Some(5), 5));
    }

    #[test]
    fn the_best_battle_is_kept() {
        let mut p = StudentProgress::default();
        let play = |p: &mut StudentProgress, similarity, chars, stars| {
            let s = Score {
                similarity,
                chars,
                stars,
            };
            p.add_battle("sun", s, format!("{chars}"), i64::from(chars));
        };
        play(&mut p, 0.5, 100, 0);
        play(&mut p, 1.0, 300, 2);
        play(&mut p, 0.95, 50, 1);
        play(&mut p, 0.99, 250, 2);
        let b = &p.battles["sun"];
        assert_eq!((b.best.chars, b.attempts), (250, 4));
        assert_eq!((b.best_code.as_str(), b.last_code.as_str()), ("250", "250"));
        assert_eq!(p.stars(), 2);
        assert_eq!(p.completion(), 0.0);
    }
}
