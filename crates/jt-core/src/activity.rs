//! Activity records: the generic way tools store progress.
//!
//! See `docs/src/data-model.md`. Each tool serializes its own typed, versioned payload
//! into [`ActivityRecord::payload`].

use crate::ids::{ToolId, UserId};
use serde::{Deserialize, Serialize};

/// Something a student did in a tool, as stored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActivityRecord {
    /// Database id.
    pub id: i64,
    /// Who did it.
    pub user_id: UserId,
    /// In which tool.
    pub tool_id: ToolId,
    /// Tool-defined event kind, e.g. `"quiz_finished"`.
    pub kind: String,
    /// Tool-defined JSON payload (a serialized, versioned Rust type).
    pub payload: serde_json::Value,
    /// Optional normalized number for quick sorting and charts.
    pub score: Option<f64>,
    /// How long the activity took, if relevant.
    pub duration_ms: Option<i64>,
    /// Unix timestamp (seconds).
    pub created_at: i64,
}

/// An activity record about to be saved (the platform fills user, tool and time).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewActivity {
    /// Tool-defined event kind.
    pub kind: String,
    /// Tool-defined JSON payload.
    pub payload: serde_json::Value,
    /// Optional normalized score.
    pub score: Option<f64>,
    /// Optional duration in milliseconds.
    pub duration_ms: Option<i64>,
}
