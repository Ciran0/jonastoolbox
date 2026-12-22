//! Activity payloads of the simulator.
//!
//! Payloads are versioned with a `v` tag so old records stay readable when the format
//! changes: add a `V2` variant, never edit `V1`.

use jt_circuits_engine::Circuit;
use jt_tool_api::ActivityRecord;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Kind of the record saved each time a student checks a level.
pub const LEVEL_CHECKED: &str = "level_checked";
/// Kind of the record saved each time a student saves (or deletes) a sandbox design.
pub const DESIGN_SAVED: &str = "design_saved";

/// Longest name of a sandbox design, in characters.
pub const MAX_NAME: usize = 40;
/// Most sandbox designs kept per student.
pub const MAX_DESIGNS: usize = 20;

/// Payload of a [`LEVEL_CHECKED`] record. `solved` and `nands` were computed by the
/// server, which ran the design itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "v")]
pub enum LevelChecked {
    /// First version.
    #[serde(rename = "1")]
    V1 {
        /// The level id (see `jt_circuits_engine::levels`).
        level: String,
        /// Whether every test passed.
        solved: bool,
        /// Size of the design in NAND gates.
        nands: u32,
        /// The design, so the student can resume and the teacher can look at it.
        circuit: Circuit,
    },
}

/// Payload of a [`DESIGN_SAVED`] record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "v")]
pub enum DesignSaved {
    /// First version.
    #[serde(rename = "1")]
    V1 {
        /// The name chosen by the student; saving again under a name replaces the design.
        name: String,
        /// The design; `None`: deleted.
        circuit: Option<Circuit>,
    },
}

/// One check of a level, read back from a record.
#[derive(Debug, Clone, PartialEq)]
pub struct Attempt {
    /// The level id.
    pub level: String,
    /// Whether it was solved.
    pub solved: bool,
    /// Size in NAND gates.
    pub nands: u32,
    /// The design checked.
    pub circuit: Circuit,
    /// Unix time.
    pub at: i64,
}

/// The attempts among `records`, oldest first (other kinds and unreadable payloads are
/// skipped).
pub fn attempts(records: &[ActivityRecord]) -> Vec<Attempt> {
    records
        .iter()
        .filter(|r| r.kind == LEVEL_CHECKED)
        .filter_map(|r| {
            let LevelChecked::V1 {
                level,
                solved,
                nands,
                circuit,
            } = serde_json::from_value(r.payload.clone()).ok()?;
            Some(Attempt {
                level,
                solved,
                nands,
                circuit,
                at: r.created_at,
            })
        })
        .collect()
}

/// The sandbox designs that still exist, by name, from records sorted oldest first.
pub fn designs(records: &[ActivityRecord]) -> BTreeMap<String, Circuit> {
    let mut out = BTreeMap::new();
    for r in records.iter().filter(|r| r.kind == DESIGN_SAVED) {
        match serde_json::from_value(r.payload.clone()) {
            Ok(DesignSaved::V1 {
                name,
                circuit: Some(c),
            }) => {
                out.insert(name, c);
            }
            Ok(DesignSaved::V1 {
                name,
                circuit: None,
            }) => {
                out.remove(&name);
            }
            Err(_) => {}
        }
    }
    out
}

/// A usable design name: trimmed, not empty, not too long.
pub fn clean_name(name: &str) -> Option<String> {
    let name = name.trim();
    let ok =
        !name.is_empty() && name.chars().count() <= MAX_NAME && !name.chars().any(char::is_control);
    ok.then(|| name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use jt_tool_api::{ToolId, UserId};

    fn saved(name: &str, circuit: Option<Circuit>) -> ActivityRecord {
        let payload = DesignSaved::V1 {
            name: name.into(),
            circuit,
        };
        ActivityRecord {
            id: 1,
            user_id: UserId(1),
            tool_id: ToolId::new("circuits").expect("valid"),
            kind: DESIGN_SAVED.into(),
            payload: serde_json::to_value(payload).expect("serializes"),
            score: None,
            duration_ms: None,
            created_at: 1,
        }
    }

    #[test]
    fn the_latest_save_of_a_name_wins() {
        let c = jt_circuits_engine::LEVELS[2].reference();
        let records = [
            saved("a", Some(Circuit::default())),
            saved("b", Some(c.clone())),
            saved("a", Some(c.clone())),
            saved("b", None),
        ];
        let d = designs(&records);
        assert_eq!(d.len(), 1);
        assert_eq!(d["a"], c);
    }

    #[test]
    fn names_are_cleaned() {
        assert_eq!(clean_name("  Mon ALU "), Some("Mon ALU".into()));
        assert_eq!(clean_name("  "), None);
        assert_eq!(clean_name(&"x".repeat(MAX_NAME + 1)), None);
    }
}
