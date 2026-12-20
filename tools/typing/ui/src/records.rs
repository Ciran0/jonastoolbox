//! Activity payloads of Dactylo.
//!
//! Payloads are versioned with a `v` tag so old records stay readable when the format
//! changes: add a `V2` variant, never edit `V1`.

use jt_tool_api::ActivityRecord;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Kind of the record saved after each finished lesson attempt.
pub const LESSON_COMPLETED: &str = "lesson_completed";

/// Payload of a [`LESSON_COMPLETED`] record. Every number is computed by the server from
/// the keystroke log (the log itself is not kept).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "v")]
pub enum LessonCompleted {
    /// First version.
    #[serde(rename = "1")]
    V1 {
        /// Lesson id (see `jt_typing_engine::LESSONS`).
        lesson: String,
        /// Words per minute.
        wpm: f64,
        /// Accuracy between 0.0 and 1.0.
        accuracy: f64,
        /// 0 to 3 stars; 0 means not passed.
        stars: u8,
        /// Wrong keystrokes.
        errors: u32,
        /// Time spent typing, in milliseconds.
        duration_ms: u32,
        /// Mistakes per expected character.
        errors_by_char: BTreeMap<char, u32>,
    },
}

/// One attempt, read back from a record.
#[derive(Debug, Clone, PartialEq)]
pub struct Attempt {
    /// Lesson id.
    pub lesson: String,
    /// Words per minute.
    pub wpm: f64,
    /// Accuracy between 0.0 and 1.0.
    pub accuracy: f64,
    /// 0 to 3 stars.
    pub stars: u8,
    /// Time spent typing, in milliseconds.
    pub duration_ms: u32,
    /// Mistakes per expected character.
    pub errors_by_char: BTreeMap<char, u32>,
    /// Unix time of the attempt.
    pub at: i64,
}

/// The attempts among `records` (other kinds and unreadable payloads are skipped).
pub fn attempts(records: &[ActivityRecord]) -> Vec<Attempt> {
    records
        .iter()
        .filter(|r| r.kind == LESSON_COMPLETED)
        .filter_map(|r| {
            let LessonCompleted::V1 {
                lesson,
                wpm,
                accuracy,
                stars,
                duration_ms,
                errors_by_char,
                ..
            } = serde_json::from_value(r.payload.clone()).ok()?;
            Some(Attempt {
                lesson,
                wpm,
                accuracy,
                stars,
                duration_ms,
                errors_by_char,
                at: r.created_at,
            })
        })
        .collect()
}
