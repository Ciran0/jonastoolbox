//! `/t/:tool`: mounts a tool's student view.
//!
//! Access is checked twice on the server: the page guard (`jt-server`) refuses to serve
//! the page to a student whose class does not have the tool, and every server function of
//! the tool checks again. The tool view is mounted outside any `<Suspense>`, so tools may
//! create resources at the top of their components.

use crate::pages::not_found::NotFound;
use crate::tools::registry;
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
