//! Server-side guards for server functions (feature `ssr`).
//!
//! Every server function starts with one of these. They read the shared [`AppState`] and
//! the request (provided as Leptos context by `jt-server`) and call `jt-services`.
//!
//! ```ignore
//! #[server]
//! pub async fn save(result: QuizResult) -> Result<(), AppError> {
//!     let user = jt_tool_api::server::require_tool_access(TOOL_ID).await?;
//!     // ... validate, then record_activity(...)
//! }
//! ```

use crate::AppError;
use http::request::Parts;
use jt_core::{ActivityRecord, ClassId, NewActivity, ToolId, User};
use jt_services::{AppState, auth, now_unix, tools};
use leptos::prelude::use_context;

/// The shared server state.
pub fn state() -> Result<AppState, AppError> {
    use_context::<AppState>().ok_or_else(|| {
        tracing::error!("AppState missing from Leptos context");
        AppError::Internal(String::new())
    })
}

/// The value of a request cookie, if present.
pub fn request_cookie(name: &str) -> Option<String> {
    let parts = use_context::<Parts>()?;
    parts
        .headers
        .get_all(http::header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|h| h.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(n, _)| *n == name)
        .map(|(_, v)| v.to_string())
}

/// A key identifying the client for login throttling: the first `X-Forwarded-For` address
/// set by Caddy, or `"direct"` when there is no proxy (local development).
pub fn client_key() -> String {
    use_context::<Parts>()
        .and_then(|p| {
            p.headers
                .get("x-forwarded-for")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        })
        .and_then(|v| v.split(',').next().map(|s| s.trim().to_string()))
        .unwrap_or_else(|| "direct".to_string())
}

/// The signed-in user, or `None`.
pub async fn current_user() -> Result<Option<User>, AppError> {
    let Some(token) = request_cookie(auth::SESSION_COOKIE) else {
        return Ok(None);
    };
    Ok(auth::current_user(&state()?, &token, now_unix()).await?)
}

/// The signed-in user, or [`AppError::Unauthenticated`].
pub async fn require_user() -> Result<User, AppError> {
    current_user().await?.ok_or(AppError::Unauthenticated)
}

/// The signed-in teacher, or an error.
pub async fn require_teacher() -> Result<User, AppError> {
    let user = require_user().await?;
    jt_services::classes::require_teacher(&user)?;
    Ok(user)
}

/// The signed-in user if they may use the tool `tool_id`, or an error.
pub async fn require_tool_access(tool_id: &str) -> Result<User, AppError> {
    let user = require_user().await?;
    let tool = ToolId::new(tool_id).map_err(|_| AppError::Invalid("unknown_tool".into()))?;
    tools::require_tool_access(&state()?, &user, &tool).await?;
    Ok(user)
}

/// The signed-in user's own records in a tool, oldest first (access is checked).
pub async fn my_records(tool_id: &str) -> Result<Vec<ActivityRecord>, AppError> {
    let user = require_user().await?;
    let tool = ToolId::new(tool_id).map_err(|_| AppError::Invalid("unknown_tool".into()))?;
    Ok(tools::my_records(&state()?, &user, &tool).await?)
}

/// The students of a class the signed-in teacher manages, and all their records in a tool
/// (oldest first). Refused to students and to teachers who do not own the class.
pub async fn class_records(
    tool_id: &str,
    class: ClassId,
) -> Result<(Vec<User>, Vec<ActivityRecord>), AppError> {
    let teacher = require_teacher().await?;
    let tool = ToolId::new(tool_id).map_err(|_| AppError::Invalid("unknown_tool".into()))?;
    Ok(tools::class_records(&state()?, &teacher, class, &tool).await?)
}

/// Saves an activity record for the signed-in user (access is checked again).
pub async fn record_activity(tool_id: &str, activity: NewActivity) -> Result<i64, AppError> {
    let user = require_user().await?;
    let tool = ToolId::new(tool_id).map_err(|_| AppError::Invalid("unknown_tool".into()))?;
    Ok(tools::record_activity(&state()?, &user, &tool, &activity, now_unix()).await?)
}

/// The settings of a class for a tool, for the teacher who owns the class, decoded into the
/// tool's settings type. Missing or unreadable settings (e.g. written by an older version)
/// give `S::default()`.
pub async fn class_settings<S>(tool_id: &str, class: ClassId) -> Result<S, AppError>
where
    S: serde::de::DeserializeOwned + Default,
{
    let teacher = require_teacher().await?;
    let tool = ToolId::new(tool_id).map_err(|_| AppError::Invalid("unknown_tool".into()))?;
    let raw = tools::class_settings(&state()?, &teacher, class, &tool).await?;
    Ok(decode_settings(raw.as_deref()))
}

/// Saves the settings of a class for a tool (teacher who owns the class). Validate them
/// (e.g. clamp numbers) before calling this.
pub async fn set_class_settings<S: serde::Serialize>(
    tool_id: &str,
    class: ClassId,
    settings: &S,
) -> Result<(), AppError> {
    let teacher = require_teacher().await?;
    let tool = ToolId::new(tool_id).map_err(|_| AppError::Invalid("unknown_tool".into()))?;
    let json = serde_json::to_string(settings).map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(tools::set_class_settings(&state()?, &teacher, class, &tool, &json, now_unix()).await?)
}

/// The settings that apply to the signed-in user in a tool (their class's; the defaults for
/// teachers). Access to the tool is checked.
pub async fn my_settings<S>(tool_id: &str) -> Result<S, AppError>
where
    S: serde::de::DeserializeOwned + Default,
{
    let user = require_user().await?;
    let tool = ToolId::new(tool_id).map_err(|_| AppError::Invalid("unknown_tool".into()))?;
    let raw = tools::my_settings(&state()?, &user, &tool).await?;
    Ok(decode_settings(raw.as_deref()))
}

fn decode_settings<S: serde::de::DeserializeOwned + Default>(raw: Option<&str>) -> S {
    raw.and_then(|json| {
        serde_json::from_str(json)
            .inspect_err(|e| tracing::warn!(error = %e, "unreadable tool settings, using defaults"))
            .ok()
    })
    .unwrap_or_default()
}
