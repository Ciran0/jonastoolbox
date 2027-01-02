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
use jt_core::{ActivityRecord, ClassId, NewActivity, ToolId, User, UserId};
use jt_services::{AppState, auth, now_unix, tools};
use leptos::prelude::use_context;
use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard};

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

/// A key identifying the client for login throttling: the last `X-Forwarded-For` address,
/// the one added by Caddy (earlier ones could be made up by the client), or `"direct"` when there is no proxy (local development).
pub fn client_key() -> String {
    use_context::<Parts>()
        .and_then(|p| {
            p.headers
                .get("x-forwarded-for")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        })
        .and_then(|v| v.rsplit(',').next().map(|s| s.trim().to_string()))
        .unwrap_or_else(|| "direct".to_string())
}

/// Heavy computations running at once (see [`run_heavy`]); the others wait.
static HEAVY: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(4);

/// Users with a heavy computation waiting or running.
static BUSY: Mutex<BTreeSet<i64>> = Mutex::new(BTreeSet::new());

/// A user's turn: one computation at a time, so that one student cannot take every place.
struct Turn(i64);

impl Turn {
    fn take(user: UserId) -> Result<Self, AppError> {
        let free = busy().insert(user.0);
        free.then(|| Turn(user.0))
            .ok_or_else(|| AppError::Invalid("still_busy".into()))
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        busy().remove(&self.0);
    }
}

fn busy() -> MutexGuard<'static, BTreeSet<i64>> {
    BUSY.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Runs a computation on input made by a student (their program, for example) on a thread of
/// its own, with a large stack: other requests are not delayed. At most four run at once, and
/// one per user. Refused, before computing, to a user who may not save its result in
/// `tool_id`. The computation must bound its own time and memory.
pub async fn run_heavy<T: Send + 'static>(
    tool_id: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, AppError> {
    let user = require_user().await?;
    let tool = ToolId::new(tool_id).map_err(|_| AppError::Invalid("unknown_tool".into()))?;
    tools::check_quota(&state()?, &user, &tool, now_unix()).await?;
    heavy(user.id, work).await
}

async fn heavy<T: Send + 'static>(
    user: UserId,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, AppError> {
    let turn = Turn::take(user)?;
    let place = HEAVY
        .acquire()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let (done, result) = tokio::sync::oneshot::channel();
    std::thread::Builder::new()
        .name("heavy".into())
        .stack_size(64 << 20)
        .spawn(move || {
            // Given back when the work ends, not when the browser disconnects.
            let _held = (turn, place);
            // The receiver is gone when the browser disconnected: nothing to tell.
            let _ = done.send(work());
        })
        .map_err(|e| AppError::Internal(e.to_string()))?;
    // An error here means that the computation panicked.
    result.await.map_err(|_| AppError::Internal(String::new()))
}

/// The signed-in user, or `None`.
pub async fn current_user() -> Result<Option<User>, AppError> {
    let Some(token) = request_cookie(auth::SESSION_COOKIE) else {
        return Ok(None);
    };
    Ok(auth::current_user(&state()?, &token, now_unix()).await?)
}

/// The signed-in user, or an error: [`AppError::Unauthenticated`] when nobody is signed in,
/// [`AppError::Forbidden`] while the first password (printed on a card) is not replaced.
pub async fn require_user() -> Result<User, AppError> {
    let user = current_user().await?.ok_or(AppError::Unauthenticated)?;
    if user.must_change_password {
        return Err(AppError::Forbidden);
    }
    Ok(user)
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[tokio::test]
    async fn a_user_has_one_heavy_computation_even_after_leaving() {
        let (finish, wait) = mpsc::channel::<()>();
        let (started, running) = tokio::sync::oneshot::channel();
        let first = tokio::spawn(heavy(UserId(1), move || {
            let _ = started.send(());
            let _ = wait.recv();
        }));
        running.await.expect("started");
        // The browser disconnects: the request is dropped, the thread still works.
        first.abort();
        let _ = first.await;
        let refused = heavy(UserId(1), || 1).await;
        assert_eq!(refused, Err(AppError::Invalid("still_busy".into())));
        assert_eq!(heavy(UserId(2), || 2).await, Ok(2));

        finish.send(()).expect("still waiting");
        while busy().contains(&1) {
            tokio::task::yield_now().await;
        }
        assert_eq!(heavy(UserId(1), || 3).await, Ok(3));
    }

    #[tokio::test]
    async fn a_panic_gives_the_turn_back() {
        let broken = heavy(UserId(3), || -> u8 { panic!("expected by the test") }).await;
        assert!(matches!(broken, Err(AppError::Internal(_))));
        while busy().contains(&3) {
            tokio::task::yield_now().await;
        }
        assert_eq!(heavy(UserId(3), || 1).await, Ok(1));
    }
}
