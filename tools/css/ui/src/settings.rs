//! The per-class settings of the tool, chosen by the teacher.

use jt_css_engine::course::LESSONS;
use serde::{Deserialize, Serialize};

/// What the students of a class may see. Stored as JSON per class; a missing field takes
/// its default, so new settings can be added without migrating anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CssSettings {
    /// Number of lessons open to students, from the first; `None`: all of them.
    pub open_lessons: Option<u8>,
    /// Whether students may reveal hints.
    pub show_hints: bool,
    /// Failed checks of an exercise after which the student may see its solution;
    /// 0: never.
    pub solution_after: u8,
    /// Whether students may play the battles.
    pub battles: bool,
}

impl Default for CssSettings {
    fn default() -> Self {
        Self {
            open_lessons: None,
            show_hints: true,
            solution_after: 5,
            battles: true,
        }
    }
}

impl CssSettings {
    /// Largest accepted value of [`CssSettings::solution_after`].
    pub const MAX_SOLUTION_AFTER: u8 = 50;

    /// The settings with every number brought into its range.
    pub fn validated(mut self) -> Self {
        let lessons = u8::try_from(LESSONS.len()).unwrap_or(u8::MAX);
        self.open_lessons = self
            .open_lessons
            .map(|n| n.clamp(1, lessons))
            .filter(|n| *n < lessons);
        self.solution_after = self.solution_after.min(Self::MAX_SOLUTION_AFTER);
        self
    }

    /// Whether the lesson at `index` (from 0) is open.
    pub fn lesson_open(&self, index: usize) -> bool {
        self.open_lessons.is_none_or(|n| index < usize::from(n))
    }

    /// Whether a student who failed an exercise `failures` times may see its solution.
    pub fn solution_visible(&self, failures: u32) -> bool {
        self.solution_after > 0 && failures >= u32::from(self.solution_after)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_ranges() {
        let s = CssSettings::default();
        assert!(s.lesson_open(LESSONS.len() - 1));
        assert!(!s.solution_visible(4) && s.solution_visible(5));
        let s = CssSettings {
            open_lessons: Some(0),
            show_hints: false,
            solution_after: 200,
            battles: false,
        }
        .validated();
        assert_eq!(s.open_lessons, Some(1));
        assert!(s.lesson_open(0) && !s.lesson_open(1));
        assert_eq!(s.solution_after, CssSettings::MAX_SOLUTION_AFTER);
        // Opening every lesson is the same as no limit.
        let all = CssSettings {
            open_lessons: Some(200),
            ..CssSettings::default()
        };
        assert_eq!(all.validated().open_lessons, None);
        let never = CssSettings {
            solution_after: 0,
            ..CssSettings::default()
        };
        assert!(!never.solution_visible(1000));
        let old: CssSettings = serde_json::from_str("{}").expect("parses");
        assert_eq!(old, CssSettings::default());
    }
}
