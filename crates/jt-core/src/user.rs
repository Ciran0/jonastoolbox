//! Users and roles.

use crate::ids::UserId;
use serde::{Deserialize, Serialize};

/// What kind of account a user has. See `docs/src/introduction.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    /// Manages classes, students and tool access; sees all statistics.
    Teacher,
    /// Uses the tools enabled for their classes.
    Student,
}

impl Role {
    /// The value stored in the database.
    pub fn as_db_str(self) -> &'static str {
        match self {
            Role::Teacher => "teacher",
            Role::Student => "student",
        }
    }

    /// Parses the value stored in the database.
    pub fn from_db_str(s: &str) -> Option<Self> {
        match s {
            "teacher" => Some(Role::Teacher),
            "student" => Some(Role::Student),
            _ => None,
        }
    }
}

/// A user as the rest of the application sees it. Never contains the password hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    /// Database id.
    pub id: UserId,
    /// Login name, lowercase ASCII, unique.
    pub username: String,
    /// First name and initial, e.g. "Léa D.".
    pub display_name: String,
    /// Teacher or student.
    pub role: Role,
    /// The password was set by the teacher and must be changed at next login.
    pub must_change_password: bool,
    /// Deactivated users cannot sign in.
    pub is_active: bool,
    /// Unix timestamp (seconds) of the last successful login.
    pub last_login_at: Option<i64>,
}

impl User {
    /// Whether this user is a teacher.
    pub fn is_teacher(&self) -> bool {
        self.role == Role::Teacher
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_round_trips_through_db_string() {
        for role in [Role::Teacher, Role::Student] {
            assert_eq!(Role::from_db_str(role.as_db_str()), Some(role));
        }
        assert_eq!(Role::from_db_str("admin"), None);
    }
}
