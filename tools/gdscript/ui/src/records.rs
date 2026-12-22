//! Activity payloads of the tutorial.
//!
//! Payloads are versioned with a `v` tag so old records stay readable when the format
//! changes: add a `V2` variant, never edit `V1`.

use jt_tool_api::ActivityRecord;
use serde::{Deserialize, Serialize};

/// Kind of the record saved each time a student checks an exercise.
pub const EXERCISE_CHECKED: &str = "exercise_checked";

/// Most bytes of code kept in a record (and accepted by the server). Every exercise fits
/// in a small fraction of this.
pub const MAX_CODE: usize = 10_000;

/// Payload of an [`EXERCISE_CHECKED`] record. `passed` was computed by the server, which
/// ran the code itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "v")]
pub enum ExerciseChecked {
    /// First version.
    #[serde(rename = "1")]
    V1 {
        /// The exercise id (see `jt_gdscript_engine::course`).
        exercise: String,
        /// Whether every check passed.
        passed: bool,
        /// The code checked, so the teacher can see it and the student can resume.
        code: String,
    },
}

/// One check of an exercise, read back from a record.
#[derive(Debug, Clone, PartialEq)]
pub struct Attempt {
    /// The exercise id.
    pub exercise: String,
    /// Whether it passed.
    pub passed: bool,
    /// The code checked.
    pub code: String,
    /// Unix time.
    pub at: i64,
}

/// The attempts among `records`, oldest first (other kinds and unreadable payloads are
/// skipped).
pub fn attempts(records: &[ActivityRecord]) -> Vec<Attempt> {
    records
        .iter()
        .filter(|r| r.kind == EXERCISE_CHECKED)
        .filter_map(|r| {
            let ExerciseChecked::V1 {
                exercise,
                passed,
                code,
            } = serde_json::from_value(r.payload.clone()).ok()?;
            Some(Attempt {
                exercise,
                passed,
                code,
                at: r.created_at,
            })
        })
        .collect()
}
