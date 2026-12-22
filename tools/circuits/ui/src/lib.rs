//! **Logic circuits**: students wire gates on a board, from a single NAND to adders and
//! memory. Each solved level can unlock a part for the next ones.
//!
//! - [`pages`]: the student's page (level list, a level, the sandbox);
//! - [`teacher`]: the teacher's page for a class: settings, progress, students' designs;
//! - [`editor`]: the state of a design being edited (undo, selection, live signals);
//! - [`board`]: the drawing of the design and its pointer and keyboard handling;
//! - [`api`]: server functions — the server simulates the design itself to grade it;
//! - [`progress`], [`records`], [`settings`], [`texts`].
//!
//! The simulator and the levels are in `jt-circuits-engine`.

pub mod api;
pub mod board;
pub mod editor;
pub mod pages;
pub mod progress;
pub mod records;
pub mod settings;
pub mod table;
pub mod teacher;
pub mod texts;

use jt_circuits_engine::LEVELS;
use jt_tool_api::{ActivityRecord, ClassId, Lang, ProgressSummary, Tool, ToolManifest, text};
use leptos::prelude::*;
use progress::StudentProgress;

/// The tool id, stored in the database. Never change it.
pub const TOOL_ID: &str = "circuits";

/// The tool's description.
pub static MANIFEST: ToolManifest = ToolManifest {
    id: TOOL_ID,
    name: text!("Circuits logiques", "Logic circuits"),
    description: text!(
        "Relie des portes logiques et construis, niveau après niveau, les briques d'un ordinateur.",
        "Wire logic gates and build, level after level, the bricks of a computer."
    ),
    icon: "💡",
};

/// The logic-circuit simulator, registered in `jt-app/src/tools/registry.rs`.
pub struct CircuitsTool;

impl Tool for CircuitsTool {
    fn manifest(&self) -> &'static ToolManifest {
        &MANIFEST
    }

    fn student_view(&self) -> AnyView {
        view! { <pages::CircuitsPage/> }.into_any()
    }

    fn summarize(&self, records: &[ActivityRecord], lang: Lang) -> ProgressSummary {
        let p = StudentProgress::from_attempts(&records::attempts(records));
        let last_activity = records.iter().map(|r| r.created_at).max();
        let word = if lang == Lang::Fr {
            "niveaux"
        } else {
            "levels"
        };
        ProgressSummary {
            last_activity,
            headline: last_activity
                .map(|_| format!("{}/{} {word}", p.solved_count(), LEVELS.len())),
            completion: Some(p.completion()),
        }
    }

    fn has_teacher_view(&self) -> bool {
        true
    }

    fn teacher_view(&self, class: ClassId) -> AnyView {
        view! { <teacher::ClassPage class/> }.into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jt_tool_api::{ToolId, UserId};

    #[test]
    fn summary_counts_solved_levels() {
        let payload = serde_json::to_value(records::LevelChecked::V1 {
            level: "wire".into(),
            solved: true,
            nands: 0,
            circuit: LEVELS[0].reference(),
        })
        .expect("serializes");
        let record = ActivityRecord {
            id: 1,
            user_id: UserId(1),
            tool_id: ToolId::new(TOOL_ID).expect("valid"),
            kind: records::LEVEL_CHECKED.into(),
            payload,
            score: Some(1.0),
            duration_ms: None,
            created_at: 100,
        };
        let s = CircuitsTool.summarize(&[record], Lang::Fr);
        assert_eq!(s.headline, Some(format!("1/{} niveaux", LEVELS.len())));
        assert_eq!(s.last_activity, Some(100));
        assert!(CircuitsTool.summarize(&[], Lang::En).headline.is_none());
    }
}
