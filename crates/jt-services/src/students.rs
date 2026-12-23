//! Student accounts (created and managed by the teacher).

use crate::auth::hash_password;
use crate::classes::{managed_class, require_teacher};
use crate::error::{ServiceError, ServiceResult, invalid};
use crate::state::AppState;
use jt_core::names::{base_username, display_name_from_input, unique_username};
use jt_core::password::generate_password;
use jt_core::{ClassId, Role, User, UserId};
use jt_db::{activity, audit, classes, sessions, users};
use serde::{Deserialize, Serialize};

/// Maximum number of students created in one go.
pub const MAX_BULK: usize = 60;

/// Login details to print on a card. The password exists only in this value: it is shown
/// once to the teacher and never stored in clear.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credentials {
    /// Student's display name.
    pub display_name: String,
    /// Login name.
    pub username: String,
    /// Generated password (the student must change it at first login).
    pub password: String,
}

/// Students of a class the teacher manages.
pub async fn students_of_class(
    state: &AppState,
    teacher: &User,
    class: ClassId,
) -> ServiceResult<Vec<User>> {
    managed_class(state, teacher, class).await?;
    Ok(users::students_of_class(&state.db, class).await?)
}

/// Creates one account per non-empty line of `names` and adds them to the class.
///
/// Names are shortened to "first name + initial" (privacy) and get a unique username.
pub async fn add_students(
    state: &AppState,
    teacher: &User,
    class: ClassId,
    names: &str,
    now: i64,
) -> ServiceResult<Vec<Credentials>> {
    managed_class(state, teacher, class).await?;
    let display_names: Vec<String> = names.lines().filter_map(display_name_from_input).collect();
    if display_names.is_empty() {
        return invalid("no_names");
    }
    if display_names.len() > MAX_BULK {
        return invalid("too_many_names");
    }

    let mut created = Vec::with_capacity(display_names.len());
    for display_name in display_names {
        let base = base_username(&display_name);
        let taken = users::usernames_with_prefix(&state.db, &base).await?;
        let username = unique_username(&base, |u| taken.iter().any(|t| t == u));
        let password = generate_password(&mut rand::thread_rng());
        let id = users::create(
            &state.db,
            &users::NewUser {
                username: username.clone(),
                display_name: display_name.clone(),
                role: Role::Student,
                password_hash: hash_password(&password).await?,
                must_change_password: true,
            },
            now,
        )
        .await?;
        classes::add_member(&state.db, class, id).await?;
        created.push(Credentials {
            display_name,
            username,
            password,
        });
    }
    audit::record(
        &state.db,
        Some(teacher.id),
        "students.created",
        &serde_json::json!({ "class": class.0, "count": created.len() }),
        now,
    )
    .await?;
    Ok(created)
}

/// Loads a student the teacher may manage: a student in at least one of the teacher's classes.
pub async fn managed_student(
    state: &AppState,
    teacher: &User,
    student: UserId,
) -> ServiceResult<User> {
    require_teacher(teacher)?;
    let user = users::get(&state.db, student).await?;
    if user.role != Role::Student {
        return Err(ServiceError::NotFound);
    }
    let owned = classes::classes_of_student(&state.db, student)
        .await?
        .iter()
        .any(|c| c.owner_id == teacher.id);
    if owned {
        Ok(user)
    } else {
        Err(ServiceError::NotFound)
    }
}

/// Gives a student a new generated password, forces a change at next login and signs
/// them out everywhere.
pub async fn reset_password(
    state: &AppState,
    teacher: &User,
    student: UserId,
    now: i64,
) -> ServiceResult<Credentials> {
    let user = managed_student(state, teacher, student).await?;
    let password = generate_password(&mut rand::thread_rng());
    users::set_password(
        &state.db,
        student,
        &hash_password(&password).await?,
        true,
        now,
    )
    .await?;
    sessions::delete_for_user(&state.db, student).await?;
    audit::record(
        &state.db,
        Some(teacher.id),
        "student.password_reset",
        &serde_json::json!({ "student": student.0 }),
        now,
    )
    .await?;
    Ok(Credentials {
        display_name: user.display_name,
        username: user.username,
        password,
    })
}

/// Activates or deactivates a student account. Deactivation signs them out.
pub async fn set_active(
    state: &AppState,
    teacher: &User,
    student: UserId,
    active: bool,
    now: i64,
) -> ServiceResult<()> {
    managed_student(state, teacher, student).await?;
    users::set_active(&state.db, student, active, now).await?;
    if !active {
        sessions::delete_for_user(&state.db, student).await?;
    }
    audit::record(
        &state.db,
        Some(teacher.id),
        if active {
            "student.activated"
        } else {
            "student.deactivated"
        },
        &serde_json::json!({ "student": student.0 }),
        now,
    )
    .await?;
    Ok(())
}

/// Changes a student's display name (shortened to first name + initial).
pub async fn rename(
    state: &AppState,
    teacher: &User,
    student: UserId,
    name: &str,
    now: i64,
) -> ServiceResult<()> {
    managed_student(state, teacher, student).await?;
    let Some(display_name) = display_name_from_input(name) else {
        return invalid("invalid_name");
    };
    Ok(users::set_display_name(&state.db, student, &display_name, now).await?)
}

/// Removes a student from one class (the account stays).
pub async fn remove_from_class(
    state: &AppState,
    teacher: &User,
    class: ClassId,
    student: UserId,
    now: i64,
) -> ServiceResult<()> {
    managed_class(state, teacher, class).await?;
    classes::remove_member(&state.db, class, student).await?;
    audit::record(
        &state.db,
        Some(teacher.id),
        "student.removed_from_class",
        &serde_json::json!({ "class": class.0, "student": student.0 }),
        now,
    )
    .await?;
    Ok(())
}

/// Deletes a student account and all their data (GDPR erasure).
pub async fn delete_student(
    state: &AppState,
    teacher: &User,
    student: UserId,
    now: i64,
) -> ServiceResult<()> {
    let user = managed_student(state, teacher, student).await?;
    users::delete(&state.db, student).await?;
    audit::record(
        &state.db,
        Some(teacher.id),
        "student.deleted",
        // The id only: the name must not outlive the account.
        &serde_json::json!({ "student": user.id.0 }),
        now,
    )
    .await?;
    Ok(())
}

/// Everything stored about a student, as JSON (GDPR access request).
pub async fn export_student(
    state: &AppState,
    teacher: &User,
    student: UserId,
    now: i64,
) -> ServiceResult<serde_json::Value> {
    let user = managed_student(state, teacher, student).await?;
    let classes: Vec<String> = classes::classes_of_student(&state.db, student)
        .await?
        .into_iter()
        .map(|c| c.name)
        .collect();
    let records: Vec<serde_json::Value> = activity::all_for_user(&state.db, student).await?
        .into_iter()
        .map(|(tool, kind, payload, at)| serde_json::json!({
            "tool": tool, "kind": kind, "at": at,
            "data": serde_json::from_str::<serde_json::Value>(&payload).unwrap_or(serde_json::Value::Null),
        }))
        .collect();
    audit::record(
        &state.db,
        Some(teacher.id),
        "student.exported",
        &serde_json::json!({ "student": student.0 }),
        now,
    )
    .await?;
    Ok(serde_json::json!({
        "username": user.username,
        "display_name": user.display_name,
        "last_login_at": user.last_login_at,
        "classes": classes,
        "activity": records,
    }))
}
