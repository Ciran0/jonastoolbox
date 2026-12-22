//! Server functions of the working-memory trainer.
//!
//! Each one starts with an access guard: `require_tool_access` (through `my_records` /
//! `my_settings`) for students' functions, `class_records` / `class_settings` (teacher who
//! owns the class) for the teacher's.

// `#[server]` generates an argument struct per function; its fields cannot carry docs.
#![allow(missing_docs)]

use crate::progress::StudentProgress;
use jt_memory_engine::{Answer, GameId, MemorySettings, SessionResult};
use jt_tool_api::{AppError, ClassId};
use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use serde::{Deserialize, Serialize};

/// What the student's game menu needs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Overview {
    /// The settings of the student's class (defaults for teachers).
    pub settings: MemorySettings,
    /// The student's results.
    pub progress: StudentProgress,
}

/// A new session: the seed of its trials and the level it starts at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionStart {
    pub seed: u64,
    pub start_level: u8,
}

/// One row of the teacher's class table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudentRow {
    pub name: String,
    pub username: String,
    pub active: bool,
    pub progress: StudentProgress,
}

/// The teacher's view of a class: its settings and every student's results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassData {
    pub settings: MemorySettings,
    pub students: Vec<StudentRow>,
}

#[cfg(feature = "ssr")]
async fn my_progress() -> Result<StudentProgress, AppError> {
    let records = jt_tool_api::server::my_records(crate::TOOL_ID).await?;
    Ok(StudentProgress::from_sessions(&crate::records::sessions(
        &records,
    )))
}

/// The signed-in user's settings and results.
#[server]
pub async fn my_overview() -> Result<Overview, AppError> {
    let settings: MemorySettings = jt_tool_api::server::my_settings(crate::TOOL_ID).await?;
    Ok(Overview {
        settings: settings.validated(),
        progress: my_progress().await?,
    })
}

/// Starts a session of `game`: a fresh seed, and the level where the last session ended.
#[server]
pub async fn start_session(game: GameId) -> Result<SessionStart, AppError> {
    let user = jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    let settings: MemorySettings = jt_tool_api::server::my_settings(crate::TOOL_ID).await?;
    if !user.is_teacher() && !settings.validated().allows(game) {
        return Err(AppError::Forbidden);
    }
    let progress = my_progress().await?;
    Ok(SessionStart {
        seed: rand::random(),
        start_level: jt_memory_engine::start_level(game, progress.next_level(game)),
    })
}

/// Saves a finished session. The server replays it from the seed and the answers: the
/// browser's own score is never trusted.
#[server(input = Json)]
pub async fn submit_session(
    game: GameId,
    seed: u64,
    start_level: u8,
    answers: Vec<Answer>,
    duration_ms: u32,
) -> Result<SessionResult, AppError> {
    use crate::records::{SESSION_FINISHED, SessionFinished};

    let user = jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    // The start level may not be higher than the one the server would give: starting
    // lower is harmless, starting higher would inflate the record.
    let allowed = jt_memory_engine::start_level(game, my_progress().await?.next_level(game));
    if start_level > allowed {
        return Err(AppError::Invalid("invalid_session".into()));
    }
    let result = jt_memory_engine::replay(game, seed, start_level, &answers).map_err(|e| {
        tracing::warn!(user = user.id.0, ?game, error = ?e, "rejected memory session");
        AppError::Invalid("invalid_session".into())
    })?;
    // A session lasts at most a few minutes per trial; cap what the browser reports.
    let duration_ms = duration_ms.min(result.trials * 120_000);
    let payload = serde_json::to_value(SessionFinished::V1 {
        game,
        seed,
        start_level: result.start_level,
        final_level: result.final_level,
        best_level: result.best_level,
        trials: result.trials,
        correct: result.correct,
        accuracy: result.accuracy,
        math_accuracy: result.math_accuracy,
        duration_ms,
    })
    .map_err(|e| AppError::Internal(e.to_string()))?;
    jt_tool_api::server::record_activity(
        crate::TOOL_ID,
        jt_tool_api::NewActivity {
            kind: SESSION_FINISHED.into(),
            payload,
            score: Some(result.accuracy),
            duration_ms: Some(i64::from(duration_ms)),
        },
    )
    .await?;
    Ok(result)
}

/// Settings and results of a class (teacher who owns the class only).
#[server]
pub async fn class_overview(class: ClassId) -> Result<ClassData, AppError> {
    let (students, records) = jt_tool_api::server::class_records(crate::TOOL_ID, class).await?;
    let settings: MemorySettings =
        jt_tool_api::server::class_settings(crate::TOOL_ID, class).await?;
    let students = students
        .into_iter()
        .map(|s| {
            let mine: Vec<_> = records
                .iter()
                .filter(|r| r.user_id == s.id)
                .cloned()
                .collect();
            StudentRow {
                name: s.display_name,
                username: s.username,
                active: s.is_active,
                progress: StudentProgress::from_sessions(&crate::records::sessions(&mine)),
            }
        })
        .collect();
    Ok(ClassData {
        settings: settings.validated(),
        students,
    })
}

/// Saves the settings of a class (teacher who owns the class only) and returns them as
/// saved (numbers clamped to their ranges).
#[server(input = Json)]
pub async fn save_settings(
    class: ClassId,
    settings: MemorySettings,
) -> Result<MemorySettings, AppError> {
    let settings = settings.validated();
    jt_tool_api::server::set_class_settings(crate::TOOL_ID, class, &settings).await?;
    Ok(settings)
}
