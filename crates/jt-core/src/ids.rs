//! Strongly typed identifiers.
//!
//! Newtypes stop a class id from being passed where a user id is expected.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Database id of a user (teacher or student).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct UserId(pub i64);

/// Database id of a class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ClassId(pub i64);

/// Stable identifier of a tool, e.g. `"typing"`.
///
/// It is stored in the database (class access, activity records), so a tool's id must
/// never change once released. Valid ids are lowercase ASCII letters, digits and `-`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ToolId(String);

/// Error returned when a string is not a valid [`ToolId`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid tool id {0:?}: use lowercase letters, digits and '-' (1-32 characters)")]
pub struct InvalidToolId(pub String);

impl ToolId {
    /// Validates and wraps a tool id.
    pub fn new(id: impl Into<String>) -> Result<Self, InvalidToolId> {
        let id = id.into();
        let valid = !id.is_empty()
            && id.len() <= 32
            && !id.starts_with('-')
            && id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if valid {
            Ok(Self(id))
        } else {
            Err(InvalidToolId(id))
        }
    }

    /// The id as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ToolId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl fmt::Display for ClassId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_tool_ids() {
        for id in ["typing", "memory-games", "a1"] {
            assert!(ToolId::new(id).is_ok(), "{id}");
        }
    }

    #[test]
    fn rejects_invalid_tool_ids() {
        for id in ["", "Typing", "with space", "-dash", "é", &"x".repeat(33)] {
            assert!(ToolId::new(id).is_err(), "{id}");
        }
    }
}
