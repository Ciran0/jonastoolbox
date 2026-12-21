//! Example tool: a ten-question mental arithmetic quiz.
//!
//! It exists to show — and to test — how a tool plugs into JonasToolbox:
//!
//! - [`ExampleTool`] implements [`jt_tool_api::Tool`] and is listed in the shell's registry;
//! - [`pages`] holds the Leptos components;
//! - [`api`] holds the server functions, each starting with an access guard;
//! - [`records`] holds the typed, versioned activity payloads.
//!
//! `cargo xtask new-tool <name>` copies this crate (and its engine) as a starting point.

pub mod api;
pub mod pages;
pub mod records;

use jt_example_engine::QUESTION_COUNT;
use jt_tool_api::{ActivityRecord, Lang, ProgressSummary, Tool, ToolManifest, text};
use leptos::prelude::*;

/// The tool id, stored in the database. Never change it.
pub const TOOL_ID: &str = "example";

/// The tool's description.
pub static MANIFEST: ToolManifest = ToolManifest {
    id: TOOL_ID,
    name: text!("Exemple : calcul mental", "Example: mental arithmetic"),
    description: text!(
        "Dix calculs à résoudre de tête. Outil de démonstration.",
        "Ten sums to solve in your head. Demonstration tool."
    ),
    icon: "🧮",
};

/// The example tool, registered in `jt-app/src/tools/registry.rs`.
pub struct ExampleTool;

impl Tool for ExampleTool {
    fn manifest(&self) -> &'static ToolManifest {
        &MANIFEST
    }

    fn student_view(&self) -> AnyView {
        view! { <pages::QuizPage/> }.into_any()
    }

    fn summarize(&self, records: &[ActivityRecord], lang: Lang) -> ProgressSummary {
        let best = records.iter().filter_map(records::correct_answers).max();
        ProgressSummary {
            last_activity: records.last().map(|r| r.created_at),
            headline: best.map(|b| match lang {
                Lang::Fr => format!("meilleur : {b}/{QUESTION_COUNT}"),
                Lang::En => format!("best: {b}/{QUESTION_COUNT}"),
            }),
            completion: best.map(|b| b as f32 / QUESTION_COUNT as f32),
        }
    }
}
