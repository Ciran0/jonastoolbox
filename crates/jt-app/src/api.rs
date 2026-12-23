//! Server functions of the shell, and the data types they exchange with the browser.
//!
//! Every function is a thin wrapper: it checks who is calling (through the guards of
//! `jt_tool_api::server`), calls `jt-services`, and converts the result. Business rules
//! and permission decisions live in `jt-services` / `jt-core`, where they are tested.

// `#[server]` generates an argument struct per function; its fields cannot carry docs.
#![allow(missing_docs)]

use jt_core::{ClassId, ClassInfo, ClassSummary, Environment, Lang, User, UserId};
use jt_tool_api::{AppError, ProgressSummary};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Who is signed in, and where this server runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionInfo {
    /// The signed-in user, if any.
    pub user: Option<User>,
    /// The deployment environment (a banner is shown outside production).
    pub environment: Environment,
}

/// A tool shown on the student's home page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolTile {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
}

/// Login details shown once after creating a student or resetting a password.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credentials {
    pub display_name: String,
    pub username: String,
    pub password: String,
}

/// Data of the teacher dashboard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dashboard {
    pub classes: Vec<ClassSummary>,
    /// Pre-filled school year for new classes.
    pub default_school_year: String,
}

/// Whether a tool is enabled for a class.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolAccess {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub enabled: bool,
}

/// Everything shown on a class page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassDetail {
    pub class: ClassInfo,
    pub students: Vec<User>,
    pub tools: Vec<ToolAccess>,
}

/// One student's row in the progress grid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressRow {
    pub student: String,
    /// One summary per column of [`ProgressGrid::tools`].
    pub cells: Vec<ProgressSummary>,
}

/// A column of the progress grid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GridTool {
    pub id: String,
    pub icon: String,
    pub name: String,
    /// The tool has a detailed statistics page (`/teacher/classes/<id>/t/<tool>`).
    pub has_view: bool,
}

/// Progress of a class in its enabled tools.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressGrid {
    /// Column headers: one per enabled tool.
    pub tools: Vec<GridTool>,
    pub rows: Vec<ProgressRow>,
}

// ---------------------------------------------------------------------------------------
// Server-only helpers
// ---------------------------------------------------------------------------------------

#[cfg(feature = "ssr")]
mod ssr {
    use super::*;
    use http::HeaderValue;
    use http::header::SET_COOKIE;
    use jt_tool_api::server::state;

    /// Adds a `Set-Cookie` header to the response. Without a maximum age, the browser forgets
    /// the cookie when it is closed.
    pub fn set_cookie(
        name: &str,
        value: &str,
        max_age_secs: Option<i64>,
        http_only: bool,
    ) -> Result<(), AppError> {
        let secure = state()?.secure_cookies;
        let mut cookie = format!("{name}={value}; Path=/; SameSite=Lax");
        if let Some(secs) = max_age_secs {
            cookie.push_str(&format!("; Max-Age={secs}"));
        }
        if http_only {
            cookie.push_str("; HttpOnly");
        }
        if secure {
            cookie.push_str("; Secure");
        }
        let header =
            HeaderValue::from_str(&cookie).map_err(|e| AppError::Internal(e.to_string()))?;
        expect_context::<leptos_axum::ResponseOptions>().append_header(SET_COOKIE, header);
        Ok(())
    }

    /// Converts service credentials into the shared type.
    pub fn creds(c: jt_services::students::Credentials) -> Credentials {
        Credentials {
            display_name: c.display_name,
            username: c.username,
            password: c.password,
        }
    }

    /// The tool registry entry for an id, or `unknown_tool`.
    pub fn known_tool(id: &str) -> Result<jt_core::ToolId, AppError> {
        crate::tools::registry::find(id)
            .map(|t| t.tool_id())
            .ok_or_else(|| AppError::Invalid("unknown_tool".into()))
    }
}

// ---------------------------------------------------------------------------------------
// Session, login, language
// ---------------------------------------------------------------------------------------

/// The signed-in user (if any) and the environment.
#[server]
pub async fn get_session() -> Result<SessionInfo, AppError> {
    let state = jt_tool_api::server::state()?;
    Ok(SessionInfo {
        user: jt_tool_api::server::current_user().await?,
        environment: state.environment,
    })
}

/// Signs in. Returns the path to go to next (password change, teacher area or home).
#[server]
pub async fn login(username: String, password: String) -> Result<String, AppError> {
    use jt_services::{auth, now_unix};
    let state = jt_tool_api::server::state()?;
    let client = jt_tool_api::server::client_key();
    let ok = auth::login(&state, &username, &password, &client, now_unix()).await?;
    // No maximum age: on a shared computer, closing the browser signs out.
    ssr::set_cookie(auth::SESSION_COOKIE, &ok.token, None, true)?;
    let next = if ok.user.must_change_password {
        "/password"
    } else if ok.user.is_teacher() {
        "/teacher"
    } else {
        "/"
    };
    Ok(next.to_string())
}

/// Signs out (closes the session and clears the cookie).
#[server]
pub async fn logout() -> Result<(), AppError> {
    use jt_services::auth;
    if let Some(token) = jt_tool_api::server::request_cookie(auth::SESSION_COOKIE) {
        auth::logout(&jt_tool_api::server::state()?, &token).await?;
    }
    ssr::set_cookie(auth::SESSION_COOKIE, "", Some(0), true)
}

/// Changes the signed-in user's password.
#[server]
pub async fn change_password(
    current: String,
    new: String,
    confirm: String,
) -> Result<(), AppError> {
    if new != confirm {
        return Err(AppError::Invalid("password_mismatch".into()));
    }
    // Not `require_user`: this is the one thing a user with a first password may do.
    let user = jt_tool_api::server::current_user()
        .await?
        .ok_or(AppError::Unauthenticated)?;
    let token =
        jt_tool_api::server::request_cookie(jt_services::auth::SESSION_COOKIE).unwrap_or_default();
    jt_services::auth::change_password(
        &jt_tool_api::server::state()?,
        &user,
        &token,
        &current,
        &new,
        jt_services::now_unix(),
    )
    .await?;
    Ok(())
}

/// Stores the chosen UI language in a cookie (one year).
#[server]
pub async fn set_language(lang: Lang) -> Result<(), AppError> {
    ssr::set_cookie(
        jt_core::lang::LANG_COOKIE,
        lang.code(),
        Some(365 * 24 * 3600),
        false,
    )
}

// ---------------------------------------------------------------------------------------
// Students
// ---------------------------------------------------------------------------------------

/// Tools the signed-in user may open (every tool for a teacher).
#[server]
pub async fn my_tools(lang: Lang) -> Result<Vec<ToolTile>, AppError> {
    let user = jt_tool_api::server::require_user().await?;
    let enabled = jt_services::tools::enabled_tools(&jt_tool_api::server::state()?, &user).await?;
    Ok(crate::tools::registry::all_tools()
        .iter()
        .filter(|t| {
            enabled
                .as_ref()
                .is_none_or(|list| list.contains(&t.tool_id()))
        })
        .map(|t| {
            let m = t.manifest();
            ToolTile {
                id: m.id.into(),
                name: m.name.get(lang).into(),
                description: m.description.get(lang).into(),
                icon: m.icon.into(),
            }
        })
        .collect())
}

/// Succeeds if the signed-in user may open the tool.
#[server]
pub async fn check_tool_access(tool: String) -> Result<(), AppError> {
    ssr::known_tool(&tool)?;
    jt_tool_api::server::require_tool_access(&tool).await?;
    Ok(())
}

// ---------------------------------------------------------------------------------------
// Teacher
// ---------------------------------------------------------------------------------------

/// The teacher's classes.
#[server]
pub async fn get_dashboard() -> Result<Dashboard, AppError> {
    let teacher = jt_tool_api::server::require_teacher().await?;
    let classes =
        jt_services::classes::my_classes(&jt_tool_api::server::state()?, &teacher).await?;
    let now = time::OffsetDateTime::now_utc();
    Ok(Dashboard {
        classes,
        default_school_year: jt_core::class::school_year_for(now.year(), u8::from(now.month())),
    })
}

/// Creates a class.
#[server]
pub async fn create_class(name: String, school_year: String) -> Result<ClassId, AppError> {
    let teacher = jt_tool_api::server::require_teacher().await?;
    Ok(jt_services::classes::create_class(
        &jt_tool_api::server::state()?,
        &teacher,
        &name,
        &school_year,
        jt_services::now_unix(),
    )
    .await?)
}

/// Everything shown on a class page.
#[server]
pub async fn get_class_detail(class: ClassId, lang: Lang) -> Result<ClassDetail, AppError> {
    let teacher = jt_tool_api::server::require_teacher().await?;
    let state = jt_tool_api::server::state()?;
    let info = jt_services::classes::managed_class(&state, &teacher, class).await?;
    let students = jt_services::students::students_of_class(&state, &teacher, class).await?;
    let enabled = jt_services::tools::class_tools(&state, &teacher, class).await?;
    let tools = crate::tools::registry::all_tools()
        .iter()
        .map(|t| ToolAccess {
            id: t.manifest().id.into(),
            name: t.manifest().name.get(lang).into(),
            icon: t.manifest().icon.into(),
            enabled: enabled.contains(&t.tool_id()),
        })
        .collect();
    Ok(ClassDetail {
        class: info,
        students,
        tools,
    })
}

/// Renames a class.
#[server]
pub async fn rename_class(
    class: ClassId,
    name: String,
    school_year: String,
) -> Result<(), AppError> {
    let teacher = jt_tool_api::server::require_teacher().await?;
    Ok(jt_services::classes::rename_class(
        &jt_tool_api::server::state()?,
        &teacher,
        class,
        &name,
        &school_year,
    )
    .await?)
}

/// Archives or restores a class.
#[server]
pub async fn set_class_archived(class: ClassId, archived: bool) -> Result<(), AppError> {
    let teacher = jt_tool_api::server::require_teacher().await?;
    Ok(jt_services::classes::set_archived(
        &jt_tool_api::server::state()?,
        &teacher,
        class,
        archived,
        jt_services::now_unix(),
    )
    .await?)
}

/// Enables or disables a tool for a class.
#[server]
pub async fn set_tool_access(class: ClassId, tool: String, enabled: bool) -> Result<(), AppError> {
    let teacher = jt_tool_api::server::require_teacher().await?;
    let tool = ssr::known_tool(&tool)?;
    Ok(jt_services::tools::set_class_tool(
        &jt_tool_api::server::state()?,
        &teacher,
        class,
        &tool,
        enabled,
        jt_services::now_unix(),
    )
    .await?)
}

/// Creates student accounts from a list of names (one per line).
#[server]
pub async fn add_students(class: ClassId, names: String) -> Result<Vec<Credentials>, AppError> {
    let teacher = jt_tool_api::server::require_teacher().await?;
    let created = jt_services::students::add_students(
        &jt_tool_api::server::state()?,
        &teacher,
        class,
        &names,
        jt_services::now_unix(),
    )
    .await?;
    Ok(created.into_iter().map(ssr::creds).collect())
}

/// Gives a student a new generated password.
#[server]
pub async fn reset_student_password(student: UserId) -> Result<Credentials, AppError> {
    let teacher = jt_tool_api::server::require_teacher().await?;
    let c = jt_services::students::reset_password(
        &jt_tool_api::server::state()?,
        &teacher,
        student,
        jt_services::now_unix(),
    )
    .await?;
    Ok(ssr::creds(c))
}

/// Activates or deactivates a student.
#[server]
pub async fn set_student_active(student: UserId, active: bool) -> Result<(), AppError> {
    let teacher = jt_tool_api::server::require_teacher().await?;
    Ok(jt_services::students::set_active(
        &jt_tool_api::server::state()?,
        &teacher,
        student,
        active,
        jt_services::now_unix(),
    )
    .await?)
}

/// Removes a student from a class.
#[server]
pub async fn remove_student(class: ClassId, student: UserId) -> Result<(), AppError> {
    let teacher = jt_tool_api::server::require_teacher().await?;
    Ok(jt_services::students::remove_from_class(
        &jt_tool_api::server::state()?,
        &teacher,
        class,
        student,
        jt_services::now_unix(),
    )
    .await?)
}

/// Deletes a student and all their data.
#[server]
pub async fn delete_student(student: UserId) -> Result<(), AppError> {
    let teacher = jt_tool_api::server::require_teacher().await?;
    Ok(jt_services::students::delete_student(
        &jt_tool_api::server::state()?,
        &teacher,
        student,
        jt_services::now_unix(),
    )
    .await?)
}

/// Progress of the class in each enabled tool.
#[server]
pub async fn class_progress(class: ClassId, lang: Lang) -> Result<ProgressGrid, AppError> {
    let teacher = jt_tool_api::server::require_teacher().await?;
    let state = jt_tool_api::server::state()?;
    let enabled = jt_services::tools::class_tools(&state, &teacher, class).await?;
    let tools: Vec<_> = crate::tools::registry::all_tools()
        .iter()
        .filter(|t| enabled.contains(&t.tool_id()))
        .collect();

    let students = jt_services::students::students_of_class(&state, &teacher, class).await?;
    let mut rows: Vec<ProgressRow> = students
        .iter()
        .map(|s| ProgressRow {
            student: s.display_name.clone(),
            cells: Vec::new(),
        })
        .collect();
    for tool in &tools {
        let (_, records) =
            jt_services::tools::class_records(&state, &teacher, class, &tool.tool_id()).await?;
        for (row, student) in rows.iter_mut().zip(&students) {
            let mine: Vec<_> = records
                .iter()
                .filter(|r| r.user_id == student.id)
                .cloned()
                .collect();
            row.cells.push(tool.summarize(&mine, lang));
        }
    }
    Ok(ProgressGrid {
        tools: tools
            .iter()
            .map(|t| GridTool {
                id: t.manifest().id.to_string(),
                icon: t.manifest().icon.to_string(),
                name: t.manifest().name.get(lang).to_string(),
                has_view: t.has_teacher_view(),
            })
            .collect(),
        rows,
    })
}
