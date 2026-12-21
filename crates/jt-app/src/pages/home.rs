//! Home page: the tools the signed-in user may open.

use crate::api::my_tools;
use crate::i18n::use_texts;
use jt_tool_api::use_lang;
use leptos::prelude::*;

/// Grid of tool tiles.
///
/// Like every page, it creates its resources at the top of the component and only reads
/// them inside `<Suspense>`: Leptos may render Suspense content twice on the server, so a
/// resource created there would not match the one created during hydration.
#[component]
pub fn HomePage() -> impl IntoView {
    let t = use_texts();
    let lang = use_lang();
    let tools = Resource::new(|| (), move |_| my_tools(lang));
    view! {
        <h1>{t.home_title}</h1>
        <Suspense fallback=move || view! { <p class="muted">{t.loading}</p> }>
            {move || Suspend::new(async move {
                match tools.await {
                    Ok(list) if list.is_empty() => view! { <p class="muted">{t.home_empty}</p> }.into_any(),
                    Ok(list) => view! {
                        <div class="tile-grid">
                            {list.into_iter().map(|tool| view! {
                                <a class="tile" href=format!("/t/{}", tool.id)>
                                    <span class="tile-icon" aria-hidden="true">{tool.icon}</span>
                                    <span class="tile-name">{tool.name}</span>
                                    <span class="tile-desc">{tool.description}</span>
                                </a>
                            }).collect_view()}
                        </div>
                    }.into_any(),
                    Err(e) => view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
                }
            })}
        </Suspense>
    }
}
