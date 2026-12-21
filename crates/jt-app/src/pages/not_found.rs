//! Fallback page for unknown URLs.

use crate::i18n::use_texts;
use leptos::prelude::*;

/// "This page does not exist."
#[component]
pub fn NotFound() -> impl IntoView {
    let t = use_texts();
    #[cfg(feature = "ssr")]
    if let Some(resp) = use_context::<leptos_axum::ResponseOptions>() {
        resp.set_status(http::StatusCode::NOT_FOUND);
    }
    view! {
        <div class="narrow">
            <p class="error-box">{t.not_found}</p>
            <a href="/">{t.back_home}</a>
        </div>
    }
}
