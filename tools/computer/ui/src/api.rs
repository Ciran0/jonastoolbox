//! Server functions of the tool.
//!
//! Each one starts with an access guard: `require_tool_access` for students' functions,
//! `class_records` / `set_class_settings` (teacher who owns the class) for the teacher's.

// `#[server]` generates an argument struct per function; its fields cannot carry docs.
#![allow(missing_docs)]

use crate::progress::StudentProgress;
use crate::settings::ComputerSettings;
use jt_computer_engine::{Answers, Grade};
use jt_tool_api::{AppError, ClassId, UserId};
use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use serde::{Deserialize, Serialize};

/// Longest time accepted for one exercise: an hour.
#[cfg(feature = "ssr")]
const MAX_DURATION_MS: u32 = 3_600_000;

/// What the student's page needs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Overview {
    /// The settings of the student's class (everything open for teachers).
    pub settings: ComputerSettings,
    /// The student's results.
    pub progress: StudentProgress,
}

/// One row of the teacher's class table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudentRow {
    pub id: UserId,
    pub name: String,
    pub username: String,
    pub active: bool,
    pub progress: StudentProgress,
}

/// The teacher's view of a class: its settings and every student's results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassData {
    pub settings: ComputerSettings,
    pub students: Vec<StudentRow>,
}

#[cfg(feature = "ssr")]
async fn settings_for(teacher: bool) -> Result<ComputerSettings, AppError> {
    if teacher {
        return Ok(ComputerSettings::default());
    }
    let s: ComputerSettings = jt_tool_api::server::my_settings(crate::TOOL_ID).await?;
    Ok(s.validated())
}

/// The signed-in user's settings and results.
#[server]
pub async fn my_overview() -> Result<Overview, AppError> {
    let user = jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    let records = jt_tool_api::server::my_records(crate::TOOL_ID).await?;
    Ok(Overview {
        settings: settings_for(user.is_teacher()).await?,
        progress: StudentProgress::from_records(&records),
    })
}

/// Grades a finished exercise and saves the result. The server replays the answers itself:
/// nothing computed by the browser is trusted, except the time spent.
#[server(input = Json)]
pub async fn submit_exercise(
    activity: String,
    seed: u32,
    answers: Answers,
    duration_ms: u32,
) -> Result<Grade, AppError> {
    use crate::records::{EXERCISE_DONE, ExerciseDone};

    let user = jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    let (index, a) = jt_computer_engine::activity(&activity).ok_or(AppError::NotFound)?;
    let settings = settings_for(user.is_teacher()).await?;
    let records = jt_tool_api::server::my_records(crate::TOOL_ID).await?;
    if !settings.activity_open(index, &StudentProgress::from_records(&records)) {
        return Err(AppError::Forbidden);
    }
    // Bounded by the engine: a few hundred answers at most, each of them cheap.
    let grade = jt_computer_engine::grade(a, seed, &answers)
        .ok_or_else(|| AppError::Invalid("bad_answers".into()))?;
    let duration_ms = duration_ms.min(MAX_DURATION_MS);
    let payload = serde_json::to_value(ExerciseDone::V1 {
        activity,
        correct: grade.correct,
        total: grade.total,
        stars: grade.stars,
        missed: grade.missed.clone(),
        duration_ms,
    })
    .map_err(|e| AppError::Internal(e.to_string()))?;
    jt_tool_api::server::record_activity(
        crate::TOOL_ID,
        jt_tool_api::NewActivity {
            kind: EXERCISE_DONE.into(),
            payload,
            score: Some(f64::from(grade.correct) / f64::from(grade.total.max(1))),
            duration_ms: Some(i64::from(duration_ms)),
        },
    )
    .await?;
    Ok(grade)
}

/// Settings and results of a class (teacher who owns the class only).
#[server]
pub async fn class_overview(class: ClassId) -> Result<ClassData, AppError> {
    let (students, records) = jt_tool_api::server::class_records(crate::TOOL_ID, class).await?;
    let settings: ComputerSettings =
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
                id: s.id,
                name: s.display_name,
                username: s.username,
                active: s.is_active,
                progress: StudentProgress::from_records(&mine),
            }
        })
        .collect();
    Ok(ClassData {
        settings: settings.validated(),
        students,
    })
}

/// Saves the settings of a class (teacher who owns the class only) and returns them as
/// saved.
#[server(input = Json)]
pub async fn save_computer_settings(
    class: ClassId,
    settings: ComputerSettings,
) -> Result<ComputerSettings, AppError> {
    let settings = settings.validated();
    jt_tool_api::server::set_class_settings(crate::TOOL_ID, class, &settings).await?;
    Ok(settings)
}
