//! Sign-in page.

use crate::api::login;
use crate::browser;
use crate::i18n::use_texts;
use jt_tool_api::ui::{Card, ErrorBox};
use jt_tool_api::use_lang;
use leptos::prelude::*;

/// Username + password form. On success, loads the next page with a full page load.
#[component]
pub fn LoginPage() -> impl IntoView {
    let t = use_texts();
    let lang = use_lang();
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);

    let submit = Action::new(move |(u, p): &(String, String)| {
        let (u, p) = (u.clone(), p.clone());
        async move {
            match login(u, p).await {
                Ok(next) => browser::hard_navigate(&next),
                Err(e) => error.set(Some(e.message(lang))),
            }
        }
    });
    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        submit.dispatch((username.get(), password.get()));
    };

    view! {
        <div class="narrow">
            <Card title=t.login_title>
                <form class="form" on:submit=on_submit>
                    <ErrorBox message=Signal::derive(move || error.get())/>
                    <label>
                        {t.username}
                        <input type="text" name="username" autocomplete="username" autocapitalize="none" spellcheck="false" required bind:value=username/>
                    </label>
                    <label>
                        {t.password}
                        <input type="password" name="password" autocomplete="current-password" required bind:value=password/>
                    </label>
                    <button class="button" type="submit" disabled=move || submit.pending().get()>{t.sign_in}</button>
                </form>
            </Card>
        </div>
    }
}
