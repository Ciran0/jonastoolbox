//! Test fixture shared by the integration tests: two teachers, their classes and students.
#![allow(dead_code, missing_docs, clippy::unwrap_used)]

use jt_core::{ClassId, ToolId, User};
use jt_db::users;
use jt_services::students::Credentials;
use jt_services::{AppState, auth, classes, students, tools};

pub const NOW: i64 = 1_800_000_000;
pub const TEACHER_PW: &str = "teacher-password";

pub struct World {
    pub state: AppState,
    /// Owns `class_a`, where `typing` is enabled.
    pub teacher: User,
    /// Another teacher, owns `class_b`.
    pub other_teacher: User,
    pub class_a: ClassId,
    pub class_b: ClassId,
    /// In `class_a`.
    pub student: User,
    pub student_creds: Credentials,
    /// In `class_b` only (no tool enabled there).
    pub outsider: User,
}

pub fn tool(id: &str) -> ToolId {
    ToolId::new(id).unwrap()
}

pub async fn world() -> World {
    let state = AppState::for_tests().await;
    let t1 = auth::create_teacher(&state, "jonas", "Jonas G.", TEACHER_PW, NOW)
        .await
        .unwrap();
    let t2 = auth::create_teacher(&state, "colleague", "Col L.", TEACHER_PW, NOW)
        .await
        .unwrap();
    let teacher = users::get(&state.db, t1).await.unwrap();
    let other_teacher = users::get(&state.db, t2).await.unwrap();

    let class_a = classes::create_class(&state, &teacher, "2B", "2026-2027", NOW)
        .await
        .unwrap();
    let class_b = classes::create_class(&state, &other_teacher, "3C", "2026-2027", NOW)
        .await
        .unwrap();
    let mut creds = students::add_students(&state, &teacher, class_a, "Léa Dupont", NOW)
        .await
        .unwrap();
    let outsider_creds = students::add_students(&state, &other_teacher, class_b, "Tom Bo", NOW)
        .await
        .unwrap();
    tools::set_class_tool(&state, &teacher, class_a, &tool("typing"), true, NOW)
        .await
        .unwrap();

    let student_creds = creds.remove(0);
    let student = users::find_with_hash(&state.db, &student_creds.username)
        .await
        .unwrap()
        .unwrap()
        .0;
    let outsider = users::find_with_hash(&state.db, &outsider_creds[0].username)
        .await
        .unwrap()
        .unwrap()
        .0;
    World {
        state,
        teacher,
        other_teacher,
        class_a,
        class_b,
        student,
        student_creds,
        outsider,
    }
}
