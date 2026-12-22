//! **Working-memory trainer**: short adaptive games built on the tasks of working-memory
//! research (digit span, Corsi blocks, visual patterns, n-back, operation span).
//!
//! - [`pages`]: the student's game menu and result screen;
//! - [`player`]: the game player — one component per kind of trial;
//! - [`teacher`]: the teacher's page for a class: settings (games offered, speed, session
//!   length) and every student's results;
//! - [`api`]: server functions — the server replays each session to recompute its score;
//! - [`progress`]: a student's results per game, computed from their sessions;
//! - [`records`]: the versioned activity payload;
//! - [`texts`]: the interface texts.
//!
//! The games themselves (trials, grading, adaptive levels) are in `jt-memory-engine`.

pub mod api;
pub mod pages;
pub mod player;
pub mod progress;
pub mod records;
pub mod teacher;
pub mod texts;

use jt_tool_api::{ActivityRecord, ClassId, Lang, ProgressSummary, Tool, ToolManifest, text};
use leptos::prelude::*;
use progress::StudentProgress;

/// The tool id, stored in the database. Never change it.
pub const TOOL_ID: &str = "memory";

/// The tool's description.
pub static MANIFEST: ToolManifest = ToolManifest {
    id: TOOL_ID,
    name: text!("Mémoire de travail", "Working memory"),
    description: text!(
        "Des jeux courts et adaptatifs pour exercer la mémoire de travail : chiffres, blocs, grilles, n-back.",
        "Short adaptive games to exercise working memory: digits, blocks, grids, n-back."
    ),
    icon: "🧠",
};

/// The working-memory trainer, registered in `jt-app/src/tools/registry.rs`.
pub struct MemoryTool;

impl Tool for MemoryTool {
    fn manifest(&self) -> &'static ToolManifest {
        &MANIFEST
    }

    fn student_view(&self) -> AnyView {
        view! { <pages::MemoryPage/> }.into_any()
    }

    fn summarize(&self, records: &[ActivityRecord], lang: Lang) -> ProgressSummary {
        let p = StudentProgress::from_sessions(&records::sessions(records));
        let headline = p.last_game.map(|game| {
            let stats = &p.games[&game];
            format!(
                "{}{} {}",
                texts::game_name(game, lang),
                texts::colon(lang),
                texts::level_label(game, stats.best_level, lang)
            )
        });
        ProgressSummary {
            last_activity: p.last_at(),
            headline,
            completion: None,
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
    use jt_memory_engine::GameId;
    use jt_tool_api::{ToolId, UserId};

    #[test]
    fn summary_shows_last_game_and_best_level() {
        let payload = serde_json::to_value(records::SessionFinished::V1 {
            game: GameId::Digits,
            seed: 1,
            start_level: 3,
            final_level: 5,
            best_level: 5,
            trials: 14,
            correct: 9,
            accuracy: 0.8,
            math_accuracy: None,
            duration_ms: 90_000,
        })
        .expect("serializes");
        let record = ActivityRecord {
            id: 1,
            user_id: UserId(1),
            tool_id: ToolId::new(TOOL_ID).expect("valid"),
            kind: records::SESSION_FINISHED.into(),
            payload,
            score: Some(0.8),
            duration_ms: Some(90_000),
            created_at: 100,
        };
        let s = MemoryTool.summarize(&[record], Lang::Fr);
        assert_eq!(
            s.headline.as_deref(),
            Some("Empan de chiffres : 5 chiffres")
        );
        assert_eq!(s.last_activity, Some(100));
        assert!(MemoryTool.summarize(&[], Lang::En).headline.is_none());
    }
}
