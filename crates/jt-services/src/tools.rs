//! Tool access per class, per-class tool settings and activity records.

use crate::classes::managed_class;
use crate::error::{ServiceError, ServiceResult, invalid};
use crate::state::AppState;
use jt_core::permissions::can_use_tool;
use jt_core::{ActivityRecord, ClassId, NewActivity, Role, ToolId, User};
use jt_db::{activity, audit, tools, users};

/// Most records a user may save in one tool per hour: far above real use, and low enough
/// that a script cannot fill the server's disk.
pub const MAX_RECORDS_PER_HOUR: i64 = 300;

/// Most bytes a user may keep in one tool. A year of hard work takes one or two MB; all of
/// it is read at each visit, so it must stay small.
pub const MAX_STORED_BYTES: i64 = 20_000_000;

/// Tool ids the user may open. For a teacher this is `None`, meaning "every tool".
pub async fn enabled_tools(state: &AppState, user: &User) -> ServiceResult<Option<Vec<ToolId>>> {
    match user.role {
        Role::Teacher if user.is_active => Ok(None),
        _ if !user.is_active => Ok(Some(Vec::new())),
        _ => Ok(Some(tools::enabled_for_student(&state.db, user.id).await?)),
    }
}

/// Fails with [`ServiceError::Forbidden`] unless `user` may use `tool`.
pub async fn require_tool_access(
    state: &AppState,
    user: &User,
    tool: &ToolId,
) -> ServiceResult<()> {
    let enabled = match enabled_tools(state, user).await? {
        None => return Ok(()),
        Some(list) => list,
    };
    if can_use_tool(user, &enabled, tool) {
        Ok(())
    } else {
        Err(ServiceError::Forbidden)
    }
}

/// Tools enabled for a class the teacher manages.
pub async fn class_tools(
    state: &AppState,
    teacher: &User,
    class: ClassId,
) -> ServiceResult<Vec<ToolId>> {
    managed_class(state, teacher, class).await?;
    Ok(tools::enabled_for_class(&state.db, class).await?)
}

/// Enables or disables a tool for a class the teacher manages.
///
/// The caller (the app) is responsible for checking that `tool` exists in the registry.
pub async fn set_class_tool(
    state: &AppState,
    teacher: &User,
    class: ClassId,
    tool: &ToolId,
    enabled: bool,
    now: i64,
) -> ServiceResult<()> {
    managed_class(state, teacher, class).await?;
    tools::set_enabled(&state.db, class, tool, enabled).await?;
    audit::record(
        &state.db,
        Some(teacher.id),
        "tool_access.changed",
        &serde_json::json!({ "class": class.0, "tool": tool.as_str(), "enabled": enabled }),
        now,
    )
    .await?;
    Ok(())
}

/// Fails unless `user` may save one more record in `tool`: access, number of records in the
/// last hour, room taken.
pub async fn check_quota(
    state: &AppState,
    user: &User,
    tool: &ToolId,
    now: i64,
) -> ServiceResult<()> {
    require_tool_access(state, user, tool).await?;
    if activity::count_since(&state.db, user.id, tool, now - 3600).await? >= MAX_RECORDS_PER_HOUR {
        return Err(ServiceError::TooManyAttempts);
    }
    if activity::stored_bytes(&state.db, user.id, tool).await? >= MAX_STORED_BYTES {
        return invalid("storage_full");
    }
    Ok(())
}

/// Saves an activity record for `user` in `tool`, after [`check_quota`].
pub async fn record_activity(
    state: &AppState,
    user: &User,
    tool: &ToolId,
    activity: &NewActivity,
    now: i64,
) -> ServiceResult<i64> {
    check_quota(state, user, tool, now).await?;
    Ok(activity::insert(&state.db, user.id, tool, activity, now).await?)
}

/// The user's own records in a tool (for "my progress" views).
pub async fn my_records(
    state: &AppState,
    user: &User,
    tool: &ToolId,
) -> ServiceResult<Vec<ActivityRecord>> {
    require_tool_access(state, user, tool).await?;
    Ok(activity::for_users(&state.db, &[user.id], tool).await?)
}

/// Students of a class and all their records in `tool`, for the teacher's statistics.
pub async fn class_records(
    state: &AppState,
    teacher: &User,
    class: ClassId,
    tool: &ToolId,
) -> ServiceResult<(Vec<User>, Vec<ActivityRecord>)> {
    managed_class(state, teacher, class).await?;
    let students = users::students_of_class(&state.db, class).await?;
    let ids: Vec<_> = students.iter().map(|s| s.id).collect();
    let records = activity::for_users(&state.db, &ids, tool).await?;
    Ok((students, records))
}

/// A class's settings for `tool` (JSON owned by the tool; `None`: defaults), for the
/// teacher who manages the class.
pub async fn class_settings(
    state: &AppState,
    teacher: &User,
    class: ClassId,
    tool: &ToolId,
) -> ServiceResult<Option<String>> {
    managed_class(state, teacher, class).await?;
    Ok(tools::settings(&state.db, class, tool).await?)
}

/// Saves a class's settings for `tool` (teacher who manages the class). The tool validates
/// the JSON before calling this; it is stored as given.
pub async fn set_class_settings(
    state: &AppState,
    teacher: &User,
    class: ClassId,
    tool: &ToolId,
    settings: &str,
    now: i64,
) -> ServiceResult<()> {
    managed_class(state, teacher, class).await?;
    tools::set_settings(&state.db, class, tool, settings).await?;
    audit::record(
        &state.db,
        Some(teacher.id),
        "tool_settings.changed",
        &serde_json::json!({ "class": class.0, "tool": tool.as_str() }),
        now,
    )
    .await?;
    Ok(())
}

/// The settings that apply to `user` in `tool`: for a student, those of their class (see
/// `jt_db::tools::settings_for_student`); for a teacher, `None` (defaults).
pub async fn my_settings(
    state: &AppState,
    user: &User,
    tool: &ToolId,
) -> ServiceResult<Option<String>> {
    require_tool_access(state, user, tool).await?;
    match user.role {
        Role::Teacher => Ok(None),
        _ => Ok(tools::settings_for_student(&state.db, user.id, tool).await?),
    }
}
