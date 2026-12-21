//! The contract between the JonasToolbox shell and its tools.
//!
//! A tool depends on this crate (and its own engine) only. It gets:
//!
//! - the [`Tool`] trait it implements and the [`ToolManifest`] describing it;
//! - [`ProgressSummary`], the common shape of progress shown in the teacher's grid;
//! - [`AppError`], the error type of every server function;
//! - [`i18n`] helpers to show text in the user's language;
//! - with the `ssr` feature, [`server`] guards: `require_user`, `require_teacher`,
//!   `require_tool_access`, `record_activity`.
//!
//! See `docs/src/adding-a-tool.md`.

pub mod error;
pub mod i18n;
#[cfg(feature = "ssr")]
pub mod server;
pub mod ui;

pub use error::AppError;
pub use i18n::{Text, use_lang};
pub use jt_core::{ActivityRecord, ClassId, Lang, NewActivity, ToolId, UserId};

use leptos::prelude::AnyView;
use serde::{Deserialize, Serialize};

/// Static description of a tool, shown in menus and in the teacher's access settings.
#[derive(Debug)]
pub struct ToolManifest {
    /// Stable id stored in the database (`[a-z0-9-]`). Never change it after release.
    pub id: &'static str,
    /// Display name.
    pub name: Text,
    /// One-sentence description.
    pub description: Text,
    /// A short glyph shown on the tool's tile (an emoji is fine).
    pub icon: &'static str,
}

/// Progress of one student in one tool, in a shape common to all tools.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProgressSummary {
    /// Unix time of the last activity, if any.
    pub last_activity: Option<i64>,
    /// The tool's main number, ready to display, e.g. "32 WPM" or "9/10".
    pub headline: Option<String>,
    /// Completion between 0.0 and 1.0, if the tool has a notion of completion.
    pub completion: Option<f32>,
}

/// Everything the shell needs from a tool. Implemented by a unit struct in each tool's UI
/// crate and listed in `jt-app/src/tools/registry.rs`.
pub trait Tool: Send + Sync + 'static {
    /// The tool's static description.
    fn manifest(&self) -> &'static ToolManifest;

    /// The student-facing page, mounted at `/t/<id>`.
    fn student_view(&self) -> AnyView;

    /// Turns one student's records (oldest first) into a summary for the teacher's grid.
    fn summarize(&self, records: &[ActivityRecord], lang: Lang) -> ProgressSummary;

    /// Whether the tool has a detailed statistics page for teachers ([`Tool::teacher_view`]).
    /// When true, the class progress grid links to it.
    fn has_teacher_view(&self) -> bool {
        false
    }

    /// The teacher's detailed statistics for one class, mounted at
    /// `/teacher/classes/<class>/t/<id>`. Only called when [`Tool::has_teacher_view`] is true.
    /// Its server functions must check access with `server::class_records` (teacher only).
    fn teacher_view(&self, _class: ClassId) -> AnyView {
        leptos::prelude::IntoAny::into_any(())
    }

    /// The manifest id as a [`ToolId`].
    ///
    /// # Panics
    /// If the manifest id is invalid — the registry test catches this before release.
    fn tool_id(&self) -> ToolId {
        ToolId::new(self.manifest().id).unwrap_or_else(|e| panic!("{e}"))
    }
}

/// Summary built from the most recent record's `score` (0.0-1.0) and the number of records;
/// a sensible default for tools without a custom summary.
pub fn default_summary(records: &[ActivityRecord]) -> ProgressSummary {
    let best = records
        .iter()
        .filter_map(|r| r.score)
        .fold(None, |best: Option<f64>, s| {
            Some(best.map_or(s, |b| b.max(s)))
        });
    ProgressSummary {
        last_activity: records.last().map(|r| r.created_at),
        headline: best.map(|b| format!("{:.0} %", b * 100.0)),
        completion: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jt_core::UserId;

    fn record(score: Option<f64>, at: i64) -> ActivityRecord {
        ActivityRecord {
            id: at,
            user_id: UserId(1),
            tool_id: ToolId::new("t").expect("valid"),
            kind: "k".into(),
            payload: serde_json::json!({}),
            score,
            duration_ms: None,
            created_at: at,
        }
    }

    #[test]
    fn default_summary_uses_best_score_and_last_time() {
        let s = default_summary(&[record(Some(0.5), 1), record(Some(0.9), 2), record(None, 3)]);
        assert_eq!(s.headline.as_deref(), Some("90 %"));
        assert_eq!(s.last_activity, Some(3));
        assert_eq!(default_summary(&[]), ProgressSummary::default());
    }
}
