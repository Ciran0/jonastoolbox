//! Page header, environment banner and language switch.
//!
//! Who may open which page is decided on the server: `jt-server`'s page guard redirects
//! anonymous users to `/login`, users who must change their password to `/password`, and
//! students away from `/teacher` and from tools their class does not have.

use crate::SessionResource;
use crate::api::{logout, set_language};
use crate::browser;
use crate::i18n::{Texts, use_texts};
use jt_core::{Environment, Lang};
use jt_tool_api::use_lang;
use leptos::prelude::*;

/// The top bar: brand, navigation for the signed-in user, language switch.
#[component]
pub fn Header() -> impl IntoView {
    let t = use_texts();
    let lang = use_lang();
    let session = expect_context::<SessionResource>();

    let sign_out = Action::new(|_: &()| async {
        let _ = logout().await;
        browser::hard_navigate("/login");
    });
    let switch = Action::new(|l: &Lang| {
        let l = *l;
        async move {
            if set_language(l).await.is_ok() {
                browser::reload();
            }
        }
    });

    let info = move || session.get().and_then(Result::ok);

    view! {
        <Transition fallback=|| ()>
            {move || info().and_then(|i| banner(i.environment, t))}
        </Transition>
        <header class="topbar">
            <a href="/" class="brand">"JonasToolbox"</a>
            <nav class="topnav">
                <Transition fallback=|| ()>
                    {move || {
                        info().and_then(|i| i.user).map(|u| {
                            view! {
                                {u.is_teacher().then(|| view! { <a href="/teacher">{t.nav_classes}</a> })}
                                <a href="/">{t.nav_tools}</a>
                                <a href="/password" class="who" title=t.change_password>{u.display_name.clone()}</a>
                                <button class="link-button" on:click=move |_| { sign_out.dispatch(()); }>{t.logout}</button>
                            }
                        })
                    }}
                </Transition>
                <span class="lang-switch">
                    {Lang::ALL
                        .iter()
                        .map(|&l| {
                            view! {
                                <button
                                    class=if l == lang { "link-button current" } else { "link-button" }
                                    aria-pressed=(l == lang).to_string()
                                    on:click=move |_| { switch.dispatch(l); }
                                >
                                    {l.code().to_uppercase()}
                                </button>
                            }
                        })
                        .collect_view()}
                </span>
            </nav>
        </header>
    }
}

/// A coloured banner naming the environment, except in production.
fn banner(env: Environment, t: &'static Texts) -> Option<impl IntoView> {
    let (class, text) = match env {
        Environment::Production => return None,
        Environment::Local => ("env-banner env-local", t.banner_local),
        Environment::Dev => ("env-banner env-dev", t.banner_dev),
        Environment::Staging => ("env-banner env-staging", t.banner_staging),
    };
    Some(view! { <div class=class>{text}</div> })
}
