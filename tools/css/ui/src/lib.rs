//! **HTML and CSS**: lessons with examples to play with, exercises checked automatically,
//! battles (drawings to copy with as little code as possible) and a free playground.
//!
//! - [`pages`]: the student's page; [`battles`]: its battles;
//! - [`teacher`]: the teacher's page for a class: settings and every student's results;
//! - [`editor`] and [`highlight`]: the code editor and its colouring;
//! - [`preview`]: the live page, the model and the comparison of the two;
//! - [`widgets`]: small display pieces;
//! - [`api`]: server functions — the server draws the code itself to grade it;
//! - [`progress`], [`records`], [`settings`], [`texts`].
//!
//! The reading and drawing of the code, the lessons and the battles are in `jt-css-engine`.

pub mod api;
pub mod battles;
pub mod editor;
pub mod highlight;
pub mod pages;
pub mod preview;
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
pub const TOOL_ID: &str = "css";

/// The tool's description.
pub static MANIFEST: ToolManifest = ToolManifest {
    id: TOOL_ID,
    name: text!("HTML et CSS", "HTML and CSS"),
    description: text!(
        "Crée des pages web : leçons, exemples à modifier, exercices, et des dessins à recopier avec le moins de code possible.",
        "Make web pages: lessons, examples to change, exercises, and drawings to copy with as little code as possible."
    ),
    icon: "🎨",
};

/// The HTML and CSS tool, registered in `jt-app/src/tools/registry.rs`.
pub struct CssTool;

impl Tool for CssTool {
    fn manifest(&self) -> &'static ToolManifest {
        &MANIFEST
    }

    fn student_view(&self) -> AnyView {
        view! { <pages::CssPage/> }.into_any()
    }

    fn summarize(&self, records: &[ActivityRecord], lang: Lang) -> ProgressSummary {
        let p = StudentProgress::from_records(records);
        let total = jt_css_engine::course::exercise_count();
        let headline = p.last_at().map(|_| {
            let word = if lang == Lang::Fr {
                "exercices"
            } else {
                "exercises"
            };
            format!("{}/{total} {word} · {} ★", p.passed_count(), p.stars())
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
    fn summary_counts_exercises_and_stars() {
        let record = |kind: &str, payload| ActivityRecord {
            id: 1,
            user_id: UserId(1),
            tool_id: ToolId::new(TOOL_ID).expect("valid"),
            kind: kind.into(),
            payload,
            score: Some(1.0),
            duration_ms: None,
            created_at: 100,
        };
        let exercise = serde_json::to_value(records::ExerciseChecked::V1 {
            exercise: "first-page".into(),
            passed: true,
            code: String::new(),
        })
        .expect("serializes");
        let battle = serde_json::to_value(records::BattlePlayed::V1 {
            battle: "sun".into(),
            similarity: 1.0,
            chars: 300,
            stars: 2,
            code: String::new(),
        })
        .expect("serializes");
        let s = CssTool.summarize(
            &[
                record(records::EXERCISE_CHECKED, exercise),
                record(records::BATTLE_PLAYED, battle),
            ],
            Lang::Fr,
        );
        let total = jt_css_engine::course::exercise_count();
        assert_eq!(s.headline, Some(format!("1/{total} exercices · 2 ★")));
        assert_eq!(s.last_activity, Some(100));
        assert!(CssTool.summarize(&[], Lang::En).headline.is_none());
    }
}
