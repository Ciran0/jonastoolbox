//! The permission matrix: every service entry point × every kind of actor.
//!
//! If you add a service function that acts on classes, students or tools, add a row here.
#![allow(missing_docs, clippy::unwrap_used)]

mod common;

use common::{NOW, tool, world};
use jt_core::NewActivity;
use jt_services::{ServiceError, classes, students, tools};

fn activity() -> NewActivity {
    NewActivity {
        kind: "done".into(),
        payload: serde_json::json!({ "v": 1 }),
        score: Some(1.0),
        duration_ms: None,
    }
}

/// Asserts that a result is a refusal (forbidden or hidden as not found).
fn refused<T: std::fmt::Debug>(r: Result<T, ServiceError>) {
    assert!(
        matches!(r, Err(ServiceError::Forbidden | ServiceError::NotFound)),
        "expected refusal, got {r:?}"
    );
}

#[tokio::test]
async fn class_management_is_owner_only() {
    let w = world().await;
    let s = &w.state;

    // Owner: allowed.
    assert_eq!(classes::my_classes(s, &w.teacher).await.unwrap().len(), 1);
    classes::rename_class(s, &w.teacher, w.class_a, "2B bis", "2026-2027")
        .await
        .unwrap();
    assert_eq!(
        students::students_of_class(s, &w.teacher, w.class_a)
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        tools::class_tools(s, &w.teacher, w.class_a).await.unwrap(),
        [tool("typing")]
    );

    // Other teacher and students: refused.
    for actor in [&w.other_teacher, &w.student, &w.outsider] {
        refused(classes::rename_class(s, actor, w.class_a, "x", "2026-2027").await);
        refused(classes::set_archived(s, actor, w.class_a, true, NOW).await);
        refused(students::students_of_class(s, actor, w.class_a).await);
        refused(students::add_students(s, actor, w.class_a, "Eve E.", NOW).await);
        refused(tools::class_tools(s, actor, w.class_a).await);
        refused(tools::set_class_tool(s, actor, w.class_a, &tool("circuits"), true, NOW).await);
        refused(tools::class_records(s, actor, w.class_a, &tool("typing")).await);
        refused(tools::class_settings(s, actor, w.class_a, &tool("typing")).await);
        refused(tools::set_class_settings(s, actor, w.class_a, &tool("typing"), "{}", NOW).await);
    }

    // Students cannot use the teacher area at all.
    refused(classes::my_classes(s, &w.student).await);
    refused(classes::create_class(s, &w.student, "hack", "2026-2027", NOW).await);
}

#[tokio::test]
async fn student_management_is_limited_to_own_students() {
    let w = world().await;
    let s = &w.state;
    let target = w.student.id;

    for actor in [&w.other_teacher, &w.student, &w.outsider] {
        refused(students::reset_password(s, actor, target, NOW).await);
        refused(students::set_active(s, actor, target, false, NOW).await);
        refused(students::export_student(s, actor, target, NOW).await);
        refused(students::delete_student(s, actor, target, NOW).await);
    }
    // A teacher cannot manage another teacher through the student functions.
    refused(students::reset_password(s, &w.teacher, w.other_teacher.id, NOW).await);

    // The owner can.
    students::export_student(s, &w.teacher, target, NOW)
        .await
        .unwrap();
    students::reset_password(s, &w.teacher, target, NOW)
        .await
        .unwrap();
    students::set_active(s, &w.teacher, target, false, NOW)
        .await
        .unwrap();
    students::delete_student(s, &w.teacher, target, NOW)
        .await
        .unwrap();
}

#[tokio::test]
async fn tool_access_follows_class_settings() {
    let w = world().await;
    let s = &w.state;
    let typing = tool("typing");

    // Student in a class with the tool enabled.
    tools::require_tool_access(s, &w.student, &typing)
        .await
        .unwrap();
    tools::record_activity(s, &w.student, &typing, &activity(), NOW)
        .await
        .unwrap();
    assert_eq!(
        tools::my_records(s, &w.student, &typing)
            .await
            .unwrap()
            .len(),
        1
    );

    // Student whose class does not have it.
    refused(tools::require_tool_access(s, &w.outsider, &typing).await);
    refused(tools::record_activity(s, &w.outsider, &typing, &activity(), NOW).await);
    refused(tools::my_records(s, &w.outsider, &typing).await);

    // A disabled tool is refused even to an otherwise allowed student.
    refused(tools::require_tool_access(s, &w.student, &tool("circuits")).await);

    // Teachers may open every tool.
    tools::require_tool_access(s, &w.teacher, &tool("circuits"))
        .await
        .unwrap();
    assert_eq!(tools::enabled_tools(s, &w.teacher).await.unwrap(), None);

    // Disabling the tool or archiving the class removes access.
    tools::set_class_tool(s, &w.teacher, w.class_a, &typing, false, NOW)
        .await
        .unwrap();
    refused(tools::require_tool_access(s, &w.student, &typing).await);
    tools::set_class_tool(s, &w.teacher, w.class_a, &typing, true, NOW)
        .await
        .unwrap();
    classes::set_archived(s, &w.teacher, w.class_a, true, NOW)
        .await
        .unwrap();
    refused(tools::require_tool_access(s, &w.student, &typing).await);
}

#[tokio::test]
async fn teacher_sees_records_of_own_class_only() {
    let w = world().await;
    let s = &w.state;
    let typing = tool("typing");
    tools::record_activity(s, &w.student, &typing, &activity(), NOW)
        .await
        .unwrap();
    let (students, records) = tools::class_records(s, &w.teacher, w.class_a, &typing)
        .await
        .unwrap();
    assert_eq!(students.len(), 1);
    assert_eq!(records.len(), 1);
    refused(tools::class_records(s, &w.other_teacher, w.class_a, &typing).await);
}

#[tokio::test]
async fn class_settings_reach_its_students_only() {
    let w = world().await;
    let s = &w.state;
    let typing = tool("typing");
    tools::set_class_settings(s, &w.teacher, w.class_a, &typing, r#"{"x":1}"#, NOW)
        .await
        .unwrap();
    assert_eq!(
        tools::class_settings(s, &w.teacher, w.class_a, &typing)
            .await
            .unwrap()
            .as_deref(),
        Some(r#"{"x":1}"#)
    );
    assert_eq!(
        tools::my_settings(s, &w.student, &typing)
            .await
            .unwrap()
            .as_deref(),
        Some(r#"{"x":1}"#)
    );
    // Teachers use the defaults; students without the tool are refused.
    assert_eq!(
        tools::my_settings(s, &w.teacher, &typing).await.unwrap(),
        None
    );
    refused(tools::my_settings(s, &w.outsider, &typing).await);
}

#[tokio::test]
async fn a_script_cannot_fill_the_disk_with_records() {
    let w = world().await;
    let record = jt_core::NewActivity {
        kind: "k".into(),
        payload: serde_json::json!({}),
        score: None,
        duration_ms: None,
    };
    let typing = tool("typing");
    let save = |at| tools::record_activity(&w.state, &w.student, &typing, &record, at);
    for _ in 0..tools::MAX_RECORDS_PER_HOUR {
        save(NOW).await.unwrap();
    }
    assert_eq!(save(NOW).await.unwrap_err(), ServiceError::TooManyAttempts);
    save(NOW + 3601).await.unwrap();
}

#[tokio::test]
async fn saved_work_has_a_maximum_size() {
    let w = world().await;
    let s = &w.state;
    let typing = tool("typing");
    let big = NewActivity {
        payload: serde_json::json!({ "v": 1, "text": "é".repeat(2_000_000) }),
        ..activity()
    };
    for _ in 0..5 {
        tools::record_activity(s, &w.student, &typing, &big, NOW)
            .await
            .unwrap();
    }
    // Later too: this limit is not per hour.
    let later = NOW + 100_000;
    assert_eq!(
        tools::record_activity(s, &w.student, &typing, &activity(), later)
            .await
            .unwrap_err(),
        ServiceError::Invalid("storage_full".into())
    );
    // What is saved stays readable.
    let kept = tools::my_records(s, &w.student, &typing).await.unwrap();
    assert_eq!(kept.len(), 5);
}
