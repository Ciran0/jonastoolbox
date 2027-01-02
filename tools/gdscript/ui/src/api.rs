//! Server functions of the tutorial.
//!
//! Each one starts with an access guard: `require_tool_access` (through `my_records` /
//! `my_settings`) for students' functions, `class_records` / `class_settings` (teacher who
//! owns the class) for the teacher's.

// `#[server]` generates an argument struct per function; its fields cannot carry docs.
#![allow(missing_docs)]

use crate::progress::StudentProgress;
use crate::settings::GdSettings;
use jt_gdscript_engine::Report;
use jt_tool_api::{AppError, ClassId};
use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use serde::{Deserialize, Serialize};

/// What the student's page needs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Overview {
    /// The settings of the student's class (defaults, everything open, for teachers).
    pub settings: GdSettings,
    /// The student's progress, including their latest code per exercise.
    pub progress: StudentProgress,
}

/// One row of the teacher's class table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudentRow {
    pub name: String,
    pub username: String,
    pub active: bool,
    pub progress: StudentProgress,
}

/// The teacher's view of a class: its settings and every student's progress.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassData {
    pub settings: GdSettings,
    pub students: Vec<StudentRow>,
}

#[cfg(feature = "ssr")]
async fn my_progress() -> Result<StudentProgress, AppError> {
    let records = jt_tool_api::server::my_records(crate::TOOL_ID).await?;
    Ok(StudentProgress::from_attempts(&crate::records::attempts(
        &records,
    )))
}

/// The signed-in user's settings and progress.
#[server]
pub async fn my_overview() -> Result<Overview, AppError> {
    let settings: GdSettings = jt_tool_api::server::my_settings(crate::TOOL_ID).await?;
    Ok(Overview {
        settings: settings.validated(),
        progress: my_progress().await?,
    })
}

/// Checks a student's code for an exercise and saves the attempt. The server runs the
/// code itself (same engine as the browser, with its step budget): the browser's own
/// verdict is never trusted.
#[server(input = Json)]
pub async fn submit_exercise(exercise: String, code: String) -> Result<Report, AppError> {
    use crate::records::{EXERCISE_CHECKED, ExerciseChecked, MAX_CODE};

    let user = jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    if code.len() > MAX_CODE {
        return Err(AppError::Invalid("code_too_long".into()));
    }
    let (lesson, ex) = jt_gdscript_engine::course::exercise(&exercise).ok_or(AppError::NotFound)?;
    let settings: GdSettings = jt_tool_api::server::my_settings(crate::TOOL_ID).await?;
    if !user.is_teacher() && !settings.validated().lesson_open(lesson) {
        return Err(AppError::Forbidden);
    }
    let (code, report) = jt_tool_api::server::run_heavy(crate::TOOL_ID, move || {
        let report = jt_gdscript_engine::check_exercise(ex, &code);
        (code, report)
    })
    .await?;
    let payload = serde_json::to_value(ExerciseChecked::V1 {
        exercise,
        passed: report.passed,
        code,
    })
    .map_err(|e| AppError::Internal(e.to_string()))?;
    jt_tool_api::server::record_activity(
        crate::TOOL_ID,
        jt_tool_api::NewActivity {
            kind: EXERCISE_CHECKED.into(),
            payload,
            score: Some(if report.passed { 1.0 } else { 0.0 }),
            duration_ms: None,
        },
    )
    .await?;
    tracing::debug!(
        user = user.id.0,
        passed = report.passed,
        "gdscript exercise checked"
    );
    Ok(report)
}

/// Settings and progress of a class (teacher who owns the class only).
#[server]
pub async fn class_overview(class: ClassId) -> Result<ClassData, AppError> {
    let (students, records) = jt_tool_api::server::class_records(crate::TOOL_ID, class).await?;
    let settings: GdSettings = jt_tool_api::server::class_settings(crate::TOOL_ID, class).await?;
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
                progress: StudentProgress::from_attempts(&crate::records::attempts(&mine)),
            }
        })
        .collect();
    Ok(ClassData {
        settings: settings.validated(),
        students,
    })
}

/// Saves the settings of a class (teacher who owns the class only) and returns them as
/// saved (numbers brought into their ranges).
#[server(input = Json)]
pub async fn save_settings(class: ClassId, settings: GdSettings) -> Result<GdSettings, AppError> {
    let settings = settings.validated();
    jt_tool_api::server::set_class_settings(crate::TOOL_ID, class, &settings).await?;
    Ok(settings)
}
