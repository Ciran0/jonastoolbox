//! Small UI building blocks shared by the shell and tools, for a consistent look.
//! Styles live in `style/main.css` under the same class names.

use leptos::prelude::*;

/// A titled white card.
#[component]
pub fn Card(
    /// Heading shown at the top of the card.
    #[prop(into, optional)]
    title: Option<String>,
    /// Card content.
    children: Children,
) -> impl IntoView {
    view! {
        <section class="card">
            {title.map(|t| view! { <h2 class="card-title">{t}</h2> })}
            {children()}
        </section>
    }
}

/// An error message box (renders nothing for `None`).
#[component]
pub fn ErrorBox(
    /// Message to show.
    #[prop(into)]
    message: Signal<Option<String>>,
) -> impl IntoView {
    move || {
        message
            .get()
            .map(|m| view! { <p class="error-box" role="alert">{m}</p> })
    }
}

/// A horizontal progress bar for a value between 0.0 and 1.0.
#[component]
pub fn ProgressBar(
    /// Progress between 0.0 and 1.0.
    value: f32,
) -> impl IntoView {
    let pct = (value.clamp(0.0, 1.0) * 100.0).round();
    view! {
        <div class="progress" role="progressbar" aria-valuenow=pct aria-valuemin="0" aria-valuemax="100">
            <div class="progress-fill" style:width=format!("{pct}%")></div>
        </div>
    }
}
