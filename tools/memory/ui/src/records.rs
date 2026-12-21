//! Activity payloads of the working-memory trainer.
//!
//! Payloads are versioned with a `v` tag so old records stay readable when the format
//! changes: add a `V2` variant, never edit `V1`.

use jt_memory_engine::GameId;
use jt_tool_api::ActivityRecord;
use serde::{Deserialize, Serialize};

/// Kind of the record saved after each finished session.
pub const SESSION_FINISHED: &str = "session_finished";

/// Payload of a [`SESSION_FINISHED`] record. Every number was recomputed by the server by
/// replaying the session (the answers themselves are not kept).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "v")]
pub enum SessionFinished {
    /// First version.
    #[serde(rename = "1")]
    V1 {
        /// The game.
        game: GameId,
        /// Seed of the session's trials.
        seed: u64,
        /// Level of the first trial.
        start_level: u8,
        /// Level the next session starts at.
        final_level: u8,
        /// Highest level passed (0: none).
        best_level: u8,
        /// Trials (n-back: blocks) played.
        trials: u32,
        /// Trials passed.
        correct: u32,
        /// Mean partial credit, 0.0-1.0.
        accuracy: f64,
        /// Operation span: share of equations judged correctly.
        math_accuracy: Option<f64>,
        /// Playing time in milliseconds (reported by the browser, capped by the server).
        duration_ms: u32,
    },
}

/// One session, read back from a record.
#[derive(Debug, Clone, PartialEq)]
pub struct Played {
    /// The game.
    pub game: GameId,
    /// Level the next session starts at.
    pub final_level: u8,
    /// Highest level passed.
    pub best_level: u8,
    /// Mean partial credit.
    pub accuracy: f64,
    /// Playing time in milliseconds.
    pub duration_ms: u32,
    /// Unix time of the session.
    pub at: i64,
}

/// The sessions among `records`, oldest first (other kinds and unreadable payloads are
/// skipped).
pub fn sessions(records: &[ActivityRecord]) -> Vec<Played> {
    records
        .iter()
        .filter(|r| r.kind == SESSION_FINISHED)
        .filter_map(|r| {
            let SessionFinished::V1 {
                game,
                final_level,
                best_level,
                accuracy,
                duration_ms,
                ..
            } = serde_json::from_value(r.payload.clone()).ok()?;
            Some(Played {
                game,
                final_level,
                best_level,
                accuracy,
                duration_ms,
                at: r.created_at,
            })
        })
        .collect()
}
