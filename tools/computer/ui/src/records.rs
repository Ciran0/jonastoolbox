//! Activity payloads of the tool.
//!
//! Payloads are versioned with a `v` tag so old records stay readable when the format
//! changes: add a `V2` variant, never edit `V1`.

use jt_tool_api::ActivityRecord;
use serde::{Deserialize, Serialize};

/// Kind of the record saved each time a student finishes an exercise.
pub const EXERCISE_DONE: &str = "exercise_done";

/// Payload of an [`EXERCISE_DONE`] record. The result was computed by the server, which
/// replayed the answers itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "v")]
pub enum ExerciseDone {
    /// First version.
    #[serde(rename = "1")]
    V1 {
        /// The exercise id (see `jt_computer_engine::activities`).
        activity: String,
        /// Right the first time.
        correct: u32,
        /// Out of.
        total: u32,
        /// 1 to 3.
        stars: u8,
        /// Ids of what was missed.
        missed: Vec<String>,
        /// Time spent, as measured by the browser.
        duration_ms: u32,
    },
}

/// Reads a record; `None` for other kinds and unreadable payloads.
pub fn read(record: &ActivityRecord) -> Option<ExerciseDone> {
    (record.kind == EXERCISE_DONE)
        .then(|| serde_json::from_value(record.payload.clone()).ok())
        .flatten()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use jt_tool_api::{ToolId, UserId};

    /// A record, for the tests of this crate.
    pub(crate) fn done(activity: &str, stars: u8, missed: &[&str], at: i64) -> ActivityRecord {
        let payload = ExerciseDone::V1 {
            activity: activity.into(),
            correct: 9,
            total: 10,
            stars,
            missed: missed.iter().map(ToString::to_string).collect(),
            duration_ms: 1_000,
        };
        ActivityRecord {
            id: 1,
            user_id: UserId(1),
            tool_id: ToolId::new(crate::TOOL_ID).expect("valid"),
            kind: EXERCISE_DONE.into(),
            payload: serde_json::to_value(payload).expect("serializes"),
            score: Some(0.9),
            duration_ms: Some(1_000),
            created_at: at,
        }
    }

    #[test]
    fn the_stored_format_stays_readable() {
        // As written in the database: this must never stop working.
        let json = serde_json::json!({
            "v": "1", "activity": "desk-locate", "correct": 9, "total": 10, "stars": 2,
            "missed": ["tower"], "duration_ms": 42000
        });
        let mut r = done("x", 1, &[], 1);
        r.payload = json;
        assert!(
            matches!(read(&r), Some(ExerciseDone::V1 { activity, .. }) if activity == "desk-locate")
        );
        r.kind = "other".into();
        assert!(read(&r).is_none());
    }
}
