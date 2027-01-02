//! Server functions of the tool.
//!
//! Each one starts with an access guard: `require_tool_access` (through `my_records` /
//! `my_settings`) for students' functions, `class_records` / `class_settings` (teacher who
//! owns the class) for the teacher's.

// `#[server]` generates an argument struct per function; its fields cannot carry docs.
#![allow(missing_docs)]

use crate::progress::StudentProgress;
use crate::settings::CssSettings;
use jt_css_engine::check::{Report, Score};
use jt_tool_api::{AppError, ClassId};
use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use serde::{Deserialize, Serialize};

/// What the student's page needs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Overview {
    /// The settings of the student's class (defaults, everything open, for teachers).
    pub settings: CssSettings,
    /// The student's progress, including their latest code.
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
    pub settings: CssSettings,
    pub students: Vec<StudentRow>,
}

/// The signed-in user's settings and progress.
#[server]
pub async fn my_overview() -> Result<Overview, AppError> {
    let settings: CssSettings = jt_tool_api::server::my_settings(crate::TOOL_ID).await?;
    let records = jt_tool_api::server::my_records(crate::TOOL_ID).await?;
    Ok(Overview {
        settings: settings.validated(),
        progress: StudentProgress::from_records(&records),
    })
}

/// Checks that the user may use the tool, that the code is not too long and that the
/// settings of the class allow the activity.
#[cfg(feature = "ssr")]
async fn allowed(code: &str, open: impl Fn(&CssSettings) -> bool) -> Result<(), AppError> {
    let user = jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    if code.len() > jt_css_engine::render::MAX_CODE {
        return Err(AppError::Invalid("code_too_long".into()));
    }
    let settings: CssSettings = jt_tool_api::server::my_settings(crate::TOOL_ID).await?;
    if !user.is_teacher() && !open(&settings.validated()) {
        return Err(AppError::Forbidden);
    }
    Ok(())
}

#[cfg(feature = "ssr")]
async fn save(kind: &str, payload: impl Serialize, score: f64) -> Result<(), AppError> {
    let payload = serde_json::to_value(payload).map_err(|e| AppError::Internal(e.to_string()))?;
    jt_tool_api::server::record_activity(
        crate::TOOL_ID,
        jt_tool_api::NewActivity {
            kind: kind.into(),
            payload,
            score: Some(score),
            duration_ms: None,
        },
    )
    .await?;
    tracing::debug!(kind, score, "css work submitted");
    Ok(())
}

/// Checks a student's code for an exercise and saves the attempt. The server reads and
/// draws the code itself: the browser's own verdict is never trusted.
#[server(input = Json)]
pub async fn submit_exercise(exercise: String, code: String) -> Result<Report, AppError> {
    let found = jt_css_engine::course::exercise(&exercise);
    allowed(&code, |s| found.is_some_and(|(l, _)| s.lesson_open(l))).await?;
    let (_, ex) = found.ok_or(AppError::NotFound)?;
    let (code, report) = jt_tool_api::server::run_heavy(crate::TOOL_ID, move || {
        let report = jt_css_engine::check::exercise(ex, &code);
        (code, report)
    })
    .await?;
    let payload = crate::records::ExerciseChecked::V1 {
        exercise,
        passed: report.passed,
        code,
    };
    let score = if report.passed { 1.0 } else { 0.0 };
    save(crate::records::EXERCISE_CHECKED, payload, score).await?;
    Ok(report)
}

/// Scores a student's code for a battle and saves the result. Same rule: the server draws
/// the code itself.
#[server(input = Json)]
pub async fn submit_battle(battle: String, code: String) -> Result<Score, AppError> {
    allowed(&code, |s| s.battles).await?;
    let (_, b) = jt_css_engine::battles::battle(&battle).ok_or(AppError::NotFound)?;
    let (code, score) = jt_tool_api::server::run_heavy(crate::TOOL_ID, move || {
        let score = jt_css_engine::check::battle(b, &code);
        (code, score)
    })
    .await?;
    let payload = crate::records::BattlePlayed::V1 {
        battle,
        similarity: score.similarity,
        chars: score.chars,
        stars: score.stars,
        code,
    };
    let share = f64::from(score.stars) / 3.0;
    save(crate::records::BATTLE_PLAYED, payload, share).await?;
    Ok(score)
}

/// Settings and progress of a class (teacher who owns the class only).
#[server]
pub async fn class_overview(class: ClassId) -> Result<ClassData, AppError> {
    let (students, records) = jt_tool_api::server::class_records(crate::TOOL_ID, class).await?;
    let settings: CssSettings = jt_tool_api::server::class_settings(crate::TOOL_ID, class).await?;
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
/// saved (numbers brought into their ranges).
#[server(input = Json)]
pub async fn save_settings(class: ClassId, settings: CssSettings) -> Result<CssSettings, AppError> {
    let settings = settings.validated();
    jt_tool_api::server::set_class_settings(crate::TOOL_ID, class, &settings).await?;
    Ok(settings)
}
