//! Activity payloads of the tool.
//!
//! Payloads are versioned with a `v` tag so old records stay readable when the format
//! changes: add a `V2` variant, never edit `V1`.

use serde::{Deserialize, Serialize};

/// Kind of the record saved each time a student checks an exercise.
pub const EXERCISE_CHECKED: &str = "exercise_checked";

/// Kind of the record saved each time a student submits a battle.
pub const BATTLE_PLAYED: &str = "battle_played";

/// Payload of an [`EXERCISE_CHECKED`] record. `passed` was computed by the server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "v")]
pub enum ExerciseChecked {
    /// First version.
    #[serde(rename = "1")]
    V1 {
        /// The exercise id (see `jt_css_engine::course`).
        exercise: String,
        /// Whether every check passed.
        passed: bool,
        /// The code checked, so the teacher can see it and the student can resume.
        code: String,
    },
}

/// Payload of a [`BATTLE_PLAYED`] record. The score was computed by the server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "v")]
pub enum BattlePlayed {
    /// First version.
    #[serde(rename = "1")]
    V1 {
        /// The battle id (see `jt_css_engine::battles`).
        battle: String,
        /// How close the drawing is to the model, from 0 to 1.
        similarity: f32,
        /// Characters of code, spaces aside.
        chars: u32,
        /// From 0 to 3.
        stars: u8,
        /// The code submitted.
        code: String,
    },
}
