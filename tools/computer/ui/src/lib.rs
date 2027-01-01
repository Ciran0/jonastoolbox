//! **Anatomy of a computer**: peripherals, ports, internal components, the Windows desktop
//! and its windows, learnt by exploring drawings, answering, building and doing.
//!
//! - [`pages`]: the student's page (chapters, exploring a scene, an exercise);
//! - [`scene`] and [`art`]: the clickable drawings;
//! - [`quiz`], [`assembly`], [`mission`]: the three kinds of exercises;
//! - [`result`]: saving a finished exercise and showing its stars;
//! - [`computer`]: the simulated Windows desktop used by the missions;
//! - [`teacher`]: the teacher's page for a class: settings, progress, difficulties;
//! - [`api`]: server functions — the server replays the answers itself to grade them;
//! - [`progress`], [`records`], [`settings`], [`texts`].
//!
//! The content and the rules are in `jt-computer-engine`.

pub mod api;
pub mod art;
pub mod assembly;
pub mod computer;
pub mod mission;
pub mod pages;
pub mod progress;
pub mod quiz;
pub mod records;
pub mod result;
pub mod scene;
pub mod settings;
pub mod teacher;
pub mod texts;

use jt_computer_engine::ACTIVITIES;
use jt_tool_api::{ActivityRecord, ClassId, Lang, ProgressSummary, Tool, ToolManifest, text};
use leptos::prelude::*;
use progress::StudentProgress;

/// The tool id, stored in the database. Never change it.
pub const TOOL_ID: &str = "computer";

/// The tool's description.
pub static MANIFEST: ToolManifest = ToolManifest {
    id: TOOL_ID,
    name: text!("Anatomie d'un ordinateur", "Anatomy of a computer"),
    description: text!(
        "Explore un PC, ses ports et ses composants, monte-le, puis maîtrise Windows en mission.",
        "Explore a PC, its ports and its components, build it, then master Windows in missions."
    ),
    icon: "🖥️",
};

/// The tool, registered in `jt-app/src/tools/registry.rs`.
pub struct ComputerTool;

impl Tool for ComputerTool {
    fn manifest(&self) -> &'static ToolManifest {
        &MANIFEST
    }

    fn student_view(&self) -> AnyView {
        view! { <pages::ComputerPage/> }.into_any()
    }

    fn summarize(&self, records: &[ActivityRecord], lang: Lang) -> ProgressSummary {
        let p = StudentProgress::from_records(records);
        let word = if lang == Lang::Fr {
            "exercices"
        } else {
            "exercises"
        };
        ProgressSummary {
            last_activity: p.last_at,
            headline: p
                .last_at
                .map(|_| format!("{}/{} {word} · {} ★", p.done(), ACTIVITIES.len(), p.stars())),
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

    #[test]
    fn summary_counts_finished_exercises() {
        let record = records::tests::done("desk-locate", 2, &["tower"], 100);
        let s = ComputerTool.summarize(&[record], Lang::Fr);
        assert_eq!(
            s.headline,
            Some(format!("1/{} exercices · 2 ★", ACTIVITIES.len()))
        );
        assert_eq!(s.last_activity, Some(100));
        assert!(ComputerTool.summarize(&[], Lang::En).headline.is_none());
    }
}
