//! Activity payloads of Dactylo.
//!
//! Payloads are versioned with a `v` tag so old records stay readable when the format
//! changes: add a `V2` variant, never edit `V1`.

use jt_tool_api::ActivityRecord;
use jt_typing_engine::Mode;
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

/// Kind of the record saved after each finished speed test.
pub const SPEED_TEST: &str = "speed_test";

/// Payload of a [`SPEED_TEST`] record, computed by the server from the keystroke log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "v")]
pub enum SpeedTestDone {
    /// First version.
    #[serde(rename = "1")]
    V1 {
        /// Time, number of words or quotation.
        mode: Mode,
        /// Words per minute, words typed right only.
        wpm: f64,
        /// Words per minute, every character typed.
        raw_wpm: f64,
        /// Accuracy between 0.0 and 1.0.
        accuracy: f64,
        /// Wrong keystrokes.
        errors: u32,
        /// Duration, in milliseconds.
        duration_ms: u32,
        /// Mistakes per expected character.
        errors_by_char: BTreeMap<char, u32>,
    },
}

/// One speed test, read back from a record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TestEntry {
    /// Time, number of words or quotation.
    pub mode: Mode,
    /// Words per minute, words typed right only.
    pub wpm: f64,
    /// Words per minute, every character typed.
    pub raw_wpm: f64,
    /// Accuracy between 0.0 and 1.0.
    pub accuracy: f64,
    /// Wrong keystrokes.
    pub errors: u32,
    /// Duration, in milliseconds.
    pub duration_ms: u32,
    /// Mistakes per expected character (not sent to the browser).
    #[serde(skip)]
    pub errors_by_char: BTreeMap<char, u32>,
    /// Unix time of the test.
    pub at: i64,
}

/// The speed tests among `records` (other kinds and unreadable payloads are skipped).
pub fn speed_tests(records: &[ActivityRecord]) -> Vec<TestEntry> {
    records
        .iter()
        .filter(|r| r.kind == SPEED_TEST)
        .filter_map(|r| {
            let SpeedTestDone::V1 {
                mode,
                wpm,
                raw_wpm,
                accuracy,
                errors,
                duration_ms,
                errors_by_char,
            } = serde_json::from_value(r.payload.clone()).ok()?;
            Some(TestEntry {
                mode,
                wpm,
                raw_wpm,
                accuracy,
                errors,
                duration_ms,
                errors_by_char,
                at: r.created_at,
            })
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use jt_tool_api::{ToolId, UserId};

    /// A record of a speed test, for the tests of this crate.
    pub(crate) fn speed_record(payload: serde_json::Value, at: i64) -> ActivityRecord {
        ActivityRecord {
            id: 1,
            user_id: UserId(1),
            tool_id: ToolId::new(crate::TOOL_ID).expect("valid"),
            kind: SPEED_TEST.into(),
            payload,
            score: None,
            duration_ms: None,
            created_at: at,
        }
    }

    #[test]
    fn the_stored_format_stays_readable() {
        // As written in the database: this must never stop working.
        let json = |mode: serde_json::Value| {
            serde_json::json!({
                "v": "1", "mode": mode, "wpm": 31.2, "raw_wpm": 35.0, "accuracy": 0.94,
                "errors": 4, "duration_ms": 30000, "errors_by_char": { "é": 3, " ": 1 }
            })
        };
        let records = [
            speed_record(json(serde_json::json!({ "time": 30 })), 1),
            speed_record(json(serde_json::json!({ "words": 25 })), 2),
            speed_record(json(serde_json::json!({ "quote": 12 })), 3),
            speed_record(serde_json::json!({ "v": "1" }), 4),
        ];
        let tests = speed_tests(&records);
        let modes: Vec<_> = tests.iter().map(|t| t.mode).collect();
        assert_eq!(modes, [Mode::Time(30), Mode::Words(25), Mode::Quote(12)]);
        assert_eq!(tests[0].errors_by_char.get(&'é'), Some(&3));
        assert!(attempts(&records).is_empty(), "not lessons");
    }
}
