//! `/t/:tool`: mounts a tool's student view; `/teacher/classes/:id/t/:tool`: its teacher
//! statistics.
//!
//! Access is checked twice on the server: the page guard (`jt-server`) refuses to serve
//! the page to a student whose class does not have the tool, and every server function of
//! the tool checks again. The tool view is mounted outside any `<Suspense>`, so tools may
//! create resources at the top of their components.

use crate::i18n::use_texts;
use crate::pages::not_found::NotFound;
use crate::tools::registry;
use jt_tool_api::ClassId;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

/// The page of one tool.
#[component]
pub fn ToolPage() -> impl IntoView {
    let params = use_params_map();
    let tool_id = Memo::new(move |_| params.with(|p| p.get("tool").unwrap_or_default()));
    move || match registry::find(&tool_id.get()) {
        Some(tool) => tool.student_view(),
        None => view! { <NotFound/> }.into_any(),
    }
}

/// A tool's statistics for one class (teachers only: the page guard refuses students, and
/// the tool's server functions check that the teacher owns the class).
#[component]
pub fn TeacherToolPage() -> impl IntoView {
    let t = use_texts();
    let params = use_params_map();
    let route = Memo::new(move |_| {
        params.with(|p| {
            let class = p
                .get("id")
                .and_then(|id| id.parse::<i64>().ok())
                .map(ClassId);
            (class, p.get("tool").unwrap_or_default())
        })
    });
    move || {
        let (class, tool_id) = route.get();
        match (
            class,
            registry::find(&tool_id).filter(|t| t.has_teacher_view()),
        ) {
            (Some(class), Some(tool)) => view! {
                <p><a href=format!("/teacher/classes/{}", class.0)>{t.back_to_class}</a></p>
                {tool.teacher_view(class)}
            }
            .into_any(),
            _ => view! { <NotFound/> }.into_any(),
        }
    }
}
