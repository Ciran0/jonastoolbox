//! **Dactylo**: learn to touch-type, lesson by lesson, on a Belgian AZERTY keyboard.
//!
//! - [`pages`]: the student's lesson list and lesson player (text, live speed and accuracy,
//!   on-screen keyboard showing the next key and finger);
//! - [`speed`]: the speed test (time, words or quotation) and the list of past tests;
//! - [`teacher`]: the teacher's class statistics (current lesson, lessons passed, WPM,
//!   accuracy, practice time, keys to work on);
//! - [`api`]: server functions — the server recomputes every result from the keystroke log;
//! - [`progress`]: a student's progress computed from their attempts;
//! - [`records`]: the versioned activity payload;
//! - [`keyboard`], [`texts`]: the keyboard component and the interface texts.
//!
//! The course itself (layout, lessons, scoring) is in the `jt-typing-engine` crate.

pub mod api;
pub mod keyboard;
pub mod pages;
pub mod progress;
pub mod records;
pub mod speed;
pub mod teacher;
pub mod texts;

use jt_tool_api::{ActivityRecord, ClassId, Lang, ProgressSummary, Tool, ToolManifest, text};
use leptos::prelude::*;
use progress::StudentProgress;

/// The tool id, stored in the database. Never change it.
pub const TOOL_ID: &str = "typing";

/// The tool's description.
pub static MANIFEST: ToolManifest = ToolManifest {
    id: TOOL_ID,
    name: text!("Dactylo", "Dactylo (typing)"),
    description: text!(
        "Apprendre à taper avec dix doigts sans regarder le clavier, leçon après leçon.",
        "Learn to type with ten fingers without looking at the keyboard, lesson by lesson."
    ),
    icon: "⌨️",
};

/// Dactylo, registered in `jt-app/src/tools/registry.rs`.
pub struct TypingTool;

impl Tool for TypingTool {
    fn manifest(&self) -> &'static ToolManifest {
        &MANIFEST
    }

    fn student_view(&self) -> AnyView {
        view! { <pages::DactyloPage/> }.into_any()
    }

    fn summarize(&self, records: &[ActivityRecord], lang: Lang) -> ProgressSummary {
        let p = StudentProgress::from_records(records);
        let total = jt_typing_engine::LESSONS.len();
        let lessons = p.recent_wpm.map(|wpm| {
            let acc = p.recent_accuracy.unwrap_or(0.0) * 100.0;
            match lang {
                Lang::Fr => format!(
                    "leçon {}/{total} · {wpm:.0} MPM · {acc:.0} %",
                    p.current_number()
                ),
                Lang::En => format!(
                    "lesson {}/{total} · {wpm:.0} WPM · {acc:.0}%",
                    p.current_number()
                ),
            }
        });
        let test = p.tests.map(|t| match lang {
            Lang::Fr => format!("test : record {:.0} MPM", t.best_wpm),
            Lang::En => format!("test: best {:.0} WPM", t.best_wpm),
        });
        let parts: Vec<String> = lessons.into_iter().chain(test).collect();
        let headline = (!parts.is_empty()).then(|| parts.join(" · "));
        ProgressSummary {
            last_activity: p.last_at,
            headline,
            completion: (p.attempts > 0).then_some(p.passed as f32 / total as f32),
        }
    }

    fn has_teacher_view(&self) -> bool {
        true
    }

    fn teacher_view(&self, class: ClassId) -> AnyView {
        view! { <teacher::ClassStats class/> }.into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jt_tool_api::{ToolId, UserId};

    #[test]
    fn summary_shows_lesson_speed_and_accuracy() {
        let payload = serde_json::to_value(records::LessonCompleted::V1 {
            lesson: "fj".into(),
            wpm: 12.4,
            accuracy: 0.931,
            stars: 2,
            errors: 3,
            duration_ms: 40_000,
            errors_by_char: Default::default(),
        })
        .expect("serializes");
        let record = ActivityRecord {
            id: 1,
            user_id: UserId(1),
            tool_id: ToolId::new(TOOL_ID).expect("valid"),
            kind: records::LESSON_COMPLETED.into(),
            payload,
            score: Some(0.931),
            duration_ms: Some(40_000),
            created_at: 100,
        };
        let s = TypingTool.summarize(&[record], Lang::Fr);
        let total = jt_typing_engine::LESSONS.len();
        assert_eq!(
            s.headline.as_deref(),
            Some(format!("leçon 2/{total} · 12 MPM · 93 %").as_str())
        );
        assert_eq!(s.last_activity, Some(100));
        assert!(TypingTool.summarize(&[], Lang::En).headline.is_none());
    }
}
