//! The per-class settings of the simulator, chosen by the teacher.

use crate::progress::StudentProgress;
use jt_circuits_engine::{LEVELS, PartKind};
use serde::{Deserialize, Serialize};

/// What the students of a class may do. Stored as JSON per class; a missing field takes
/// its default, so new settings can be added without migrating anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CircuitSettings {
    /// Number of levels open to students, from the first; `None`: all of them.
    pub open_levels: Option<u8>,
    /// Whether students may do the open levels in any order. Otherwise each level opens
    /// when the one before it is solved.
    pub free_order: bool,
    /// Whether students may reveal hints.
    pub show_hints: bool,
    /// Whether students may use the sandbox.
    pub sandbox: bool,
}

impl Default for CircuitSettings {
    fn default() -> Self {
        Self {
            open_levels: None,
            free_order: false,
            show_hints: true,
            sandbox: true,
        }
    }
}

impl CircuitSettings {
    /// Everything open: what teachers get when they try the tool.
    pub fn everything() -> Self {
        Self {
            free_order: true,
            ..Self::default()
        }
    }

    /// The settings with every number brought into its range.
    pub fn validated(mut self) -> Self {
        let levels = u8::try_from(LEVELS.len()).unwrap_or(u8::MAX);
        self.open_levels = self
            .open_levels
            .map(|n| n.clamp(1, levels))
            .filter(|n| *n < levels);
        self
    }

    /// Whether a student with this progress may do the level at `index` (from 0).
    pub fn level_open(&self, index: usize, progress: &StudentProgress) -> bool {
        let Some(level) = LEVELS.get(index) else {
            return false;
        };
        let offered = self.open_levels.is_none_or(|n| index < usize::from(n));
        offered
            && (self.free_order
                || index == 0
                || progress.solved(level.id)
                || progress.solved(LEVELS[index - 1].id))
    }

    /// The parts of the sandbox: those the student has unlocked, or all of them when the
    /// order is free.
    pub fn sandbox_parts(&self, progress: &StudentProgress) -> Vec<PartKind> {
        LEVELS
            .iter()
            .filter(|l| self.free_order || progress.solved(l.id))
            .filter_map(|l| l.unlocks)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::Attempt;

    fn solved(levels: &[&str]) -> StudentProgress {
        let attempts: Vec<Attempt> = levels
            .iter()
            .map(|l| Attempt {
                level: (*l).into(),
                solved: true,
                nands: 1,
                circuit: jt_circuits_engine::Circuit::default(),
                at: 1,
            })
            .collect();
        StudentProgress::from_attempts(&attempts)
    }

    #[test]
    fn levels_open_one_after_the_other() {
        let s = CircuitSettings::default();
        let none = StudentProgress::default();
        assert!(s.level_open(0, &none) && !s.level_open(1, &none));
        let p = solved(&["wire", "nand"]);
        assert!(s.level_open(2, &p) && !s.level_open(3, &p));
        assert!(!s.level_open(LEVELS.len(), &p));
        assert_eq!(s.sandbox_parts(&p), [PartKind::Nand]);
        let free = CircuitSettings::everything();
        assert!(free.level_open(LEVELS.len() - 1, &none));
        assert_eq!(free.sandbox_parts(&none), PartKind::UNLOCKABLE);
    }

    #[test]
    fn the_teacher_limit_always_applies() {
        let s = CircuitSettings {
            open_levels: Some(2),
            free_order: true,
            ..CircuitSettings::default()
        };
        let p = solved(&["wire", "nand", "not"]);
        assert!(s.level_open(1, &p) && !s.level_open(2, &p));
    }

    #[test]
    fn numbers_are_brought_into_range() {
        let with = |n| CircuitSettings {
            open_levels: Some(n),
            ..CircuitSettings::default()
        };
        assert_eq!(with(0).validated().open_levels, Some(1));
        assert_eq!(with(200).validated().open_levels, None);
        let old: CircuitSettings = serde_json::from_str("{}").expect("parses");
        assert_eq!(old, CircuitSettings::default());
    }
}
