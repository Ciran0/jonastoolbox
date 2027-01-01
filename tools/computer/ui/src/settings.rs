//! Settings of the tool for a class, chosen by the teacher.

use crate::progress::StudentProgress;
use jt_computer_engine::{ACTIVITIES, Chapter};
use serde::{Deserialize, Serialize};

/// The settings. Missing fields take their default value, so fields can be added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ComputerSettings {
    /// Chapters that students cannot open yet.
    pub closed: Vec<Chapter>,
    /// Exercises open one after the other.
    pub in_order: bool,
    /// Students may ask how to do a step of a mission.
    pub show_help: bool,
}

impl Default for ComputerSettings {
    fn default() -> Self {
        Self {
            closed: Vec::new(),
            in_order: false,
            show_help: true,
        }
    }
}

impl ComputerSettings {
    /// The same settings, each chapter listed once.
    pub fn validated(mut self) -> Self {
        self.closed.sort_unstable();
        self.closed.dedup();
        self
    }

    /// Whether students may open a chapter.
    pub fn chapter_open(&self, c: Chapter) -> bool {
        !self.closed.contains(&c)
    }

    /// Whether a student may do the exercise at `index`.
    pub fn activity_open(&self, index: usize, p: &StudentProgress) -> bool {
        let Some(a) = ACTIVITIES.get(index) else {
            return false;
        };
        self.chapter_open(a.chapter)
            && (!self.in_order
                || p.stars_in(a.id) > 0
                || ACTIVITIES[..index]
                    .iter()
                    .all(|b| !self.chapter_open(b.chapter) || p.stars_in(b.id) > 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_chapters_and_order() {
        let mut p = StudentProgress::default();
        let mut s = ComputerSettings::default();
        assert!(s.activity_open(ACTIVITIES.len() - 1, &p));
        assert!(!s.activity_open(ACTIVITIES.len(), &p));
        s.in_order = true;
        assert!(s.activity_open(0, &p) && !s.activity_open(1, &p));
        p.add(ACTIVITIES[0].id, 1, &[]);
        assert!(s.activity_open(1, &p) && !s.activity_open(2, &p));
        // A closed chapter does not block the next one.
        s.closed = vec![Chapter::Desk];
        let first_port = ACTIVITIES
            .iter()
            .position(|a| a.chapter == Chapter::Ports)
            .expect("exists");
        assert!(!s.activity_open(1, &p) && s.activity_open(first_port, &p));
    }

    #[test]
    fn missing_fields_take_their_default() {
        let s: ComputerSettings = serde_json::from_str("{}").expect("reads");
        assert_eq!(s, ComputerSettings::default());
        let s: ComputerSettings =
            serde_json::from_str(r#"{"closed":["ports","ports"]}"#).expect("reads");
        assert_eq!(s.validated().closed, [Chapter::Ports]);
    }
}
