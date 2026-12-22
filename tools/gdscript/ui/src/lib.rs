//! **GDScript tutorial**: lessons that teach the basics of programming in GDScript, with
//! a code editor, runnable examples, a drawing turtle and automatically checked exercises.
//!
//! - [`pages`]: the student's page (lesson list, lesson, exercises);
//! - [`teacher`]: the teacher's page for a class: settings and every student's progress;
//! - [`editor`] and [`highlight`]: the code editor and its colouring;
//! - [`widgets`]: console, checks, turtle drawing, lesson text;
//! - [`api`]: server functions — the server runs the code itself to grade it;
//! - [`progress`], [`records`], [`settings`], [`texts`].
//!
//! The interpreter and the course content are in `jt-gdscript-engine`.

pub mod api;
pub mod editor;
pub mod highlight;
pub mod pages;
pub mod progress;
pub mod records;
pub mod settings;
pub mod teacher;
pub mod texts;
pub mod widgets;

use jt_tool_api::{ActivityRecord, ClassId, Lang, ProgressSummary, Tool, ToolManifest, text};
use leptos::prelude::*;
use progress::StudentProgress;

/// The tool id, stored in the database. Never change it.
pub const TOOL_ID: &str = "gdscript";

/// The tool's description.
pub static MANIFEST: ToolManifest = ToolManifest {
    id: TOOL_ID,
    name: text!("GDScript pas à pas", "GDScript step by step"),
    description: text!(
        "Apprends à programmer avec le langage de Godot : leçons, exemples et exercices corrigés automatiquement.",
        "Learn to program with Godot's language: lessons, examples and automatically checked exercises."
    ),
    icon: "🤖",
};

/// The GDScript tutorial, registered in `jt-app/src/tools/registry.rs`.
pub struct GdscriptTool;

impl Tool for GdscriptTool {
    fn manifest(&self) -> &'static ToolManifest {
        &MANIFEST
    }

    fn student_view(&self) -> AnyView {
        view! { <pages::GdscriptPage/> }.into_any()
    }

    fn summarize(&self, records: &[ActivityRecord], lang: Lang) -> ProgressSummary {
        let p = StudentProgress::from_attempts(&records::attempts(records));
        let total = jt_gdscript_engine::course::exercise_count();
        let headline = p.last_at().map(|_| {
            let word = if lang == Lang::Fr {
                "exercices"
            } else {
                "exercises"
            };
            format!("{}/{total} {word}", p.passed_count())
        });
        ProgressSummary {
            last_activity: p.last_at(),
            headline,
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
    fn summary_counts_passed_exercises() {
        let payload = serde_json::to_value(records::ExerciseChecked::V1 {
            exercise: "hello".into(),
            passed: true,
            code: "func _ready():\n\tprint(\"Hello, Godot!\")".into(),
        })
        .expect("serializes");
        let record = ActivityRecord {
            id: 1,
            user_id: UserId(1),
            tool_id: ToolId::new(TOOL_ID).expect("valid"),
            kind: records::EXERCISE_CHECKED.into(),
            payload,
            score: Some(1.0),
            duration_ms: None,
            created_at: 100,
        };
        let s = GdscriptTool.summarize(&[record], Lang::Fr);
        let total = jt_gdscript_engine::course::exercise_count();
        assert_eq!(s.headline, Some(format!("1/{total} exercices")));
        assert_eq!(s.last_activity, Some(100));
        assert!(GdscriptTool.summarize(&[], Lang::En).headline.is_none());
    }
}
