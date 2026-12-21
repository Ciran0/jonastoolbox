//! Classes (groups of students owned by a teacher).

use crate::ids::{ClassId, UserId};
use serde::{Deserialize, Serialize};

/// A class as stored in the database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassInfo {
    /// Database id.
    pub id: ClassId,
    /// The teacher who manages the class.
    pub owner_id: UserId,
    /// Display name, e.g. "2e B informatique".
    pub name: String,
    /// School year, e.g. "2026-2027".
    pub school_year: String,
    /// Archived classes keep their data but give no tool access.
    pub archived: bool,
}

/// A class with its number of students, for lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassSummary {
    /// The class itself.
    pub class: ClassInfo,
    /// Number of students in the class.
    pub student_count: i64,
}

/// Returns the school year containing the given month, e.g. `(2026, 12)` → `"2026-2027"`.
///
/// Belgian school years start in late August / September, so August belongs to the
/// coming year.
pub fn school_year_for(year: i32, month: u8) -> String {
    let start = if month >= 8 { year } else { year - 1 };
    format!("{start}-{}", start + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn school_year_switches_in_august() {
        assert_eq!(school_year_for(2026, 12), "2026-2027");
        assert_eq!(school_year_for(2027, 3), "2026-2027");
        assert_eq!(school_year_for(2027, 8), "2027-2028");
    }
}
