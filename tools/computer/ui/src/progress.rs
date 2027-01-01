//! A student's results, computed from their records.
//!
//! Shared by the student's page, the teacher's table and the progress grid, so all three
//! always agree.

use crate::records::{ExerciseDone, read};
use jt_computer_engine::{ACTIVITIES, Chapter};
use jt_tool_api::ActivityRecord;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Results in one exercise.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Stat {
    /// Best number of stars.
    pub stars: u8,
    /// Times finished.
    pub attempts: u32,
}

/// Everything known about one student.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StudentProgress {
    /// Results by exercise id.
    pub exercises: BTreeMap<String, Stat>,
    /// How often each thing was missed, by subject id.
    pub missed: BTreeMap<String, u32>,
    /// Time spent, in milliseconds.
    pub time_ms: u64,
    /// Unix time of the latest exercise.
    pub last_at: Option<i64>,
}

impl StudentProgress {
    /// Adds up the records of one student.
    pub fn from_records(records: &[ActivityRecord]) -> Self {
        let mut p = Self::default();
        for r in records {
            let Some(ExerciseDone::V1 {
                activity,
                stars,
                missed,
                duration_ms,
                ..
            }) = read(r)
            else {
                continue;
            };
            p.add(&activity, stars, &missed);
            p.time_ms += u64::from(duration_ms);
            p.last_at = p.last_at.max(Some(r.created_at));
        }
        p
    }

    /// Adds a finished exercise.
    pub fn add(&mut self, activity: &str, stars: u8, missed: &[String]) {
        let s = self.exercises.entry(activity.to_string()).or_default();
        s.stars = s.stars.max(stars);
        s.attempts += 1;
        for m in missed {
            *self.missed.entry(m.clone()).or_default() += 1;
        }
    }

    /// Best stars in an exercise (0: never finished).
    pub fn stars_in(&self, id: &str) -> u8 {
        self.exercises.get(id).map_or(0, |s| s.stars)
    }

    /// Exercises finished (those that still exist).
    pub fn done(&self) -> usize {
        ACTIVITIES
            .iter()
            .filter(|a| self.stars_in(a.id) > 0)
            .count()
    }

    /// All stars.
    pub fn stars(&self) -> u32 {
        ACTIVITIES
            .iter()
            .map(|a| u32::from(self.stars_in(a.id)))
            .sum()
    }

    /// Stars won in a chapter and the most there are.
    pub fn chapter(&self, c: Chapter) -> (u32, u32) {
        ACTIVITIES
            .iter()
            .filter(|a| a.chapter == c)
            .fold((0, 0), |(won, all), a| {
                (won + u32::from(self.stars_in(a.id)), all + 3)
            })
    }

    /// Share of the exercises finished.
    pub fn completion(&self) -> f32 {
        self.done() as f32 / ACTIVITIES.len() as f32
    }

    /// What was missed, most often first.
    pub fn hardest(&self, n: usize) -> Vec<(&str, u32)> {
        let mut all: Vec<_> = self.missed.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        all.sort_by_key(|(_, v)| std::cmp::Reverse(*v));
        all.truncate(n);
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::tests::done;

    #[test]
    fn the_best_result_counts_and_mistakes_add_up() {
        let p = StudentProgress::from_records(&[
            done("desk-locate", 1, &["tower", "router"], 10),
            done("desk-locate", 3, &[], 20),
            done("desk-name", 2, &["router"], 30),
            done("removed-exercise", 3, &[], 40),
        ]);
        assert_eq!((p.done(), p.stars()), (2, 5));
        assert_eq!(p.chapter(Chapter::Desk), (5, 12));
        assert_eq!(p.hardest(1), [("router", 2)]);
        assert_eq!((p.time_ms, p.last_at), (4_000, Some(40)));
    }
}
