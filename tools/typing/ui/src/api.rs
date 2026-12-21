//! Server functions of Dactylo.
//!
//! Each one starts with an access guard: `require_tool_access` for students' functions,
//! `class_records` (teacher who owns the class) for statistics.

// `#[server]` generates an argument struct per function; its fields cannot carry docs.
#![allow(missing_docs)]

use crate::progress::StudentProgress;
use jt_tool_api::{AppError, ClassId};
use jt_typing_engine::Keystroke;
use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use serde::{Deserialize, Serialize};

/// The server's verdict on a finished lesson.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttemptResult {
    pub wpm: f64,
    pub accuracy: f64,
    pub errors: u32,
    pub stars: u8,
}

/// One row of the teacher's class table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudentRow {
    pub name: String,
    pub username: String,
    pub active: bool,
    pub progress: StudentProgress,
}

/// What the lesson list needs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LessonListData {
    pub progress: StudentProgress,
    /// Every lesson may be opened (teachers, to try the course).
    pub all_unlocked: bool,
}

/// The signed-in user's progress (stars per lesson, current lesson…).
#[server]
pub async fn my_progress() -> Result<LessonListData, AppError> {
    let user = jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    let records = jt_tool_api::server::my_records(crate::TOOL_ID).await?;
    Ok(LessonListData {
        progress: StudentProgress::from_attempts(&crate::records::attempts(&records)),
        all_unlocked: user.is_teacher(),
    })
}

/// Saves a finished lesson. The statistics are recomputed here from the keystroke log:
/// the browser's own numbers are never trusted.
#[server(input = Json)]
pub async fn submit_lesson(
    lesson: String,
    keys: Vec<Keystroke>,
) -> Result<AttemptResult, AppError> {
    use crate::records::{LESSON_COMPLETED, LessonCompleted};

    let user = jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    let index = jt_typing_engine::lesson_index(&lesson)
        .ok_or_else(|| AppError::Invalid("unknown_lesson".into()))?;
    let def = &jt_typing_engine::LESSONS[index];

    // Students follow the course in order; the teacher may try any lesson.
    if !user.is_teacher() {
        let records = jt_tool_api::server::my_records(crate::TOOL_ID).await?;
        let progress = StudentProgress::from_attempts(&crate::records::attempts(&records));
        if !progress.is_unlocked(index) {
            return Err(AppError::Invalid("lesson_locked".into()));
        }
    }

    let stats = jt_typing_engine::replay(def.text, &keys).map_err(|e| {
        tracing::warn!(user = user.id.0, lesson, error = ?e, "rejected typing log");
        AppError::Invalid("invalid_attempt".into())
    })?;
    let stars = jt_typing_engine::stars(&stats, def);
    let payload = serde_json::to_value(LessonCompleted::V1 {
        lesson,
        wpm: stats.wpm,
        accuracy: stats.accuracy,
        stars,
        errors: stats.errors,
        duration_ms: stats.duration_ms,
        errors_by_char: stats.errors_by_char.clone(),
    })
    .map_err(|e| AppError::Internal(e.to_string()))?;
    jt_tool_api::server::record_activity(
        crate::TOOL_ID,
        jt_tool_api::NewActivity {
            kind: LESSON_COMPLETED.into(),
            payload,
            score: Some(stats.accuracy),
            duration_ms: Some(i64::from(stats.duration_ms)),
        },
    )
    .await?;
    Ok(AttemptResult {
        wpm: stats.wpm,
        accuracy: stats.accuracy,
        errors: stats.errors,
        stars,
    })
}

/// Typing statistics of every student of a class (teacher who owns the class only).
#[server]
pub async fn class_stats(class: ClassId) -> Result<Vec<StudentRow>, AppError> {
    let (students, records) = jt_tool_api::server::class_records(crate::TOOL_ID, class).await?;
    Ok(students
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
                progress: StudentProgress::from_attempts(&crate::records::attempts(&mine)),
            }
        })
        .collect())
}
