//! Class management (teacher only).

use crate::error::{ServiceError, ServiceResult, invalid};
use crate::state::AppState;
use jt_core::permissions::{can_access_teacher_area, can_manage_class};
use jt_core::{ClassId, ClassInfo, ClassSummary, User};
use jt_db::{audit, classes};

/// Maximum length of a class name.
const MAX_NAME_LEN: usize = 80;

/// Fails unless `user` is an active teacher.
pub fn require_teacher(user: &User) -> ServiceResult<()> {
    if can_access_teacher_area(user) {
        Ok(())
    } else {
        Err(ServiceError::Forbidden)
    }
}

/// Loads a class and checks that `user` manages it.
///
/// A class owned by someone else is reported as [`ServiceError::NotFound`], so ids of
/// other teachers' classes cannot be probed.
pub async fn managed_class(
    state: &AppState,
    user: &User,
    class: ClassId,
) -> ServiceResult<ClassInfo> {
    require_teacher(user)?;
    let info = classes::get(&state.db, class).await?;
    if can_manage_class(user, &info) {
        Ok(info)
    } else {
        Err(ServiceError::NotFound)
    }
}

/// The teacher's classes with student counts.
pub async fn my_classes(state: &AppState, user: &User) -> ServiceResult<Vec<ClassSummary>> {
    require_teacher(user)?;
    Ok(classes::list_for_owner(&state.db, user.id).await?)
}

/// Creates a class owned by `user`.
pub async fn create_class(
    state: &AppState,
    user: &User,
    name: &str,
    school_year: &str,
    now: i64,
) -> ServiceResult<ClassId> {
    require_teacher(user)?;
    let (name, school_year) = validate(name, school_year)?;
    let id = classes::create(&state.db, user.id, &name, &school_year, now).await?;
    audit::record(
        &state.db,
        Some(user.id),
        "class.created",
        &serde_json::json!({ "class": id.0, "name": name }),
        now,
    )
    .await?;
    Ok(id)
}

/// Renames a class or changes its school year.
pub async fn rename_class(
    state: &AppState,
    user: &User,
    class: ClassId,
    name: &str,
    school_year: &str,
) -> ServiceResult<()> {
    managed_class(state, user, class).await?;
    let (name, school_year) = validate(name, school_year)?;
    Ok(classes::rename(&state.db, class, &name, &school_year).await?)
}

/// Archives or restores a class. Archived classes give no tool access.
pub async fn set_archived(
    state: &AppState,
    user: &User,
    class: ClassId,
    archived: bool,
    now: i64,
) -> ServiceResult<()> {
    managed_class(state, user, class).await?;
    classes::set_archived(&state.db, class, archived.then_some(now)).await?;
    let action = if archived {
        "class.archived"
    } else {
        "class.restored"
    };
    audit::record(
        &state.db,
        Some(user.id),
        action,
        &serde_json::json!({ "class": class.0 }),
        now,
    )
    .await?;
    Ok(())
}

fn validate(name: &str, school_year: &str) -> ServiceResult<(String, String)> {
    let name = name.trim();
    let year = school_year.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_LEN {
        return invalid("invalid_class_name");
    }
    let valid_year = year.split_once('-').is_some_and(|(a, b)| {
        matches!((a.parse::<i32>(), b.parse::<i32>()), (Ok(a), Ok(b)) if b == a + 1 && (2000..2100).contains(&a))
    });
    if !valid_year {
        return invalid("invalid_school_year");
    }
    Ok((name.to_string(), year.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_names_and_years() {
        assert!(validate(" 2B ", "2026-2027").is_ok());
        assert!(validate("", "2026-2027").is_err());
        assert!(validate("2B", "2026-2028").is_err());
        assert!(validate("2B", "2026").is_err());
        assert!(validate(&"x".repeat(81), "2026-2027").is_err());
    }
}
