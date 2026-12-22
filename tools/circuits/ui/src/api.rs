//! Server functions of the simulator.
//!
//! Each one starts with an access guard: `require_tool_access` for students' functions,
//! `class_records` / `set_class_settings` (teacher who owns the class) for the teacher's.

// `#[server]` generates an argument struct per function; its fields cannot carry docs.
#![allow(missing_docs)]

use crate::progress::StudentProgress;
use crate::settings::CircuitSettings;
use jt_circuits_engine::{Circuit, Report};
use jt_tool_api::{AppError, ClassId, UserId};
use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What the student's page needs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Overview {
    /// The settings of the student's class (everything open for teachers).
    pub settings: CircuitSettings,
    /// The student's progress, including their latest design per level.
    pub progress: StudentProgress,
    /// The student's sandbox designs, by name.
    pub designs: BTreeMap<String, Circuit>,
}

/// One row of the teacher's class table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudentRow {
    pub id: UserId,
    pub name: String,
    pub username: String,
    pub active: bool,
    /// Progress without the designs (see [`load_student_work`]).
    pub progress: StudentProgress,
    /// Unix time of the latest activity, sandbox included.
    pub last_at: Option<i64>,
}

/// The teacher's view of a class: its settings and every student's progress.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassData {
    pub settings: CircuitSettings,
    pub students: Vec<StudentRow>,
}

/// One student's designs, for the teacher.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudentWork {
    /// Progress with the latest design of each level.
    pub progress: StudentProgress,
    /// Sandbox designs, by name.
    pub designs: BTreeMap<String, Circuit>,
}

/// The settings that apply to a user: those of their class, or everything for a teacher.
#[cfg(feature = "ssr")]
async fn settings_for(teacher: bool) -> Result<CircuitSettings, AppError> {
    if teacher {
        return Ok(CircuitSettings::everything());
    }
    let s: CircuitSettings = jt_tool_api::server::my_settings(crate::TOOL_ID).await?;
    Ok(s.validated())
}

/// The signed-in user's settings, progress and designs.
#[server]
pub async fn my_overview() -> Result<Overview, AppError> {
    let user = jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    let records = jt_tool_api::server::my_records(crate::TOOL_ID).await?;
    Ok(Overview {
        settings: settings_for(user.is_teacher()).await?,
        progress: StudentProgress::from_attempts(&crate::records::attempts(&records)),
        designs: crate::records::designs(&records),
    })
}

/// Checks a student's design for a level and saves the attempt. The server simulates the
/// design itself: nothing computed by the browser is trusted.
#[server(input = Json)]
pub async fn submit_design(level: String, circuit: Circuit) -> Result<Report, AppError> {
    use crate::records::{LEVEL_CHECKED, LevelChecked, attempts};

    let user = jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    let (index, l) = jt_circuits_engine::levels::level(&level).ok_or(AppError::NotFound)?;
    let settings = settings_for(user.is_teacher()).await?;
    let records = jt_tool_api::server::my_records(crate::TOOL_ID).await?;
    let progress = StudentProgress::from_attempts(&attempts(&records));
    if !settings.level_open(index, &progress) {
        return Err(AppError::Forbidden);
    }
    let report = jt_circuits_engine::check_level(l, &circuit)
        .map_err(|_| AppError::Invalid("bad_circuit".into()))?;
    let payload = serde_json::to_value(LevelChecked::V1 {
        level,
        solved: report.solved,
        nands: report.nands,
        circuit,
    })
    .map_err(|e| AppError::Internal(e.to_string()))?;
    jt_tool_api::server::record_activity(
        crate::TOOL_ID,
        jt_tool_api::NewActivity {
            kind: LEVEL_CHECKED.into(),
            payload,
            score: Some(if report.solved { 1.0 } else { 0.0 }),
            duration_ms: None,
        },
    )
    .await?;
    Ok(report)
}

/// Saves a sandbox design under a name (`None`: deletes it). Returns the name as saved.
#[server(input = Json)]
pub async fn save_design(name: String, circuit: Option<Circuit>) -> Result<String, AppError> {
    use crate::records::{DESIGN_SAVED, DesignSaved, MAX_DESIGNS, clean_name, designs};

    let user = jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    if !settings_for(user.is_teacher()).await?.sandbox {
        return Err(AppError::Forbidden);
    }
    let name = clean_name(&name).ok_or_else(|| AppError::Invalid("bad_name".into()))?;
    let existing = designs(&jt_tool_api::server::my_records(crate::TOOL_ID).await?);
    match &circuit {
        Some(c) => {
            c.validate()
                .map_err(|_| AppError::Invalid("bad_circuit".into()))?;
            if !existing.contains_key(&name) && existing.len() >= MAX_DESIGNS {
                return Err(AppError::Invalid("too_many_designs".into()));
            }
        }
        None if !existing.contains_key(&name) => return Err(AppError::NotFound),
        None => {}
    }
    let payload = serde_json::to_value(DesignSaved::V1 {
        name: name.clone(),
        circuit,
    })
    .map_err(|e| AppError::Internal(e.to_string()))?;
    jt_tool_api::server::record_activity(
        crate::TOOL_ID,
        jt_tool_api::NewActivity {
            kind: DESIGN_SAVED.into(),
            payload,
            score: None,
            duration_ms: None,
        },
    )
    .await?;
    Ok(name)
}

/// Settings and progress of a class (teacher who owns the class only).
#[server]
pub async fn class_overview(class: ClassId) -> Result<ClassData, AppError> {
    let (students, records) = jt_tool_api::server::class_records(crate::TOOL_ID, class).await?;
    let settings: CircuitSettings =
        jt_tool_api::server::class_settings(crate::TOOL_ID, class).await?;
    let students = students
        .into_iter()
        .map(|s| {
            let mine: Vec<_> = records
                .iter()
                .filter(|r| r.user_id == s.id)
                .cloned()
                .collect();
            let progress = StudentProgress::from_attempts(&crate::records::attempts(&mine));
            StudentRow {
                id: s.id,
                name: s.display_name,
                username: s.username,
                active: s.is_active,
                progress: progress.without_circuits(),
                last_at: mine.iter().map(|r| r.created_at).max(),
            }
        })
        .collect();
    Ok(ClassData {
        settings: settings.validated(),
        students,
    })
}

/// The designs of one student of a class (teacher who owns the class only).
#[server]
pub async fn load_student_work(class: ClassId, student: UserId) -> Result<StudentWork, AppError> {
    let (students, mut records) = jt_tool_api::server::class_records(crate::TOOL_ID, class).await?;
    if !students.iter().any(|s| s.id == student) {
        return Err(AppError::NotFound);
    }
    records.retain(|r| r.user_id == student);
    Ok(StudentWork {
        progress: StudentProgress::from_attempts(&crate::records::attempts(&records)),
        designs: crate::records::designs(&records),
    })
}

/// Saves the settings of a class (teacher who owns the class only) and returns them as
/// saved (numbers brought into their ranges).
#[server(input = Json)]
pub async fn save_circuit_settings(
    class: ClassId,
    settings: CircuitSettings,
) -> Result<CircuitSettings, AppError> {
    let settings = settings.validated();
    jt_tool_api::server::set_class_settings(crate::TOOL_ID, class, &settings).await?;
    Ok(settings)
}
