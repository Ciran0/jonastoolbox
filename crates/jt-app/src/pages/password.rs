//! Password change page (forced after the first login with a generated password).

use crate::SessionResource;
use crate::api::change_password;
use crate::browser;
use crate::i18n::use_texts;
use jt_tool_api::ui::{Card, ErrorBox};
use jt_tool_api::use_lang;
use leptos::prelude::*;

/// Current / new / confirm form.
#[component]
pub fn PasswordPage() -> impl IntoView {
    let t = use_texts();
    let lang = use_lang();
    let session = expect_context::<SessionResource>();
    let current = RwSignal::new(String::new());
    let new = RwSignal::new(String::new());
    let confirm = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);

    let submit = Action::new(move |(c, n, k): &(String, String, String)| {
        let (c, n, k) = (c.clone(), n.clone(), k.clone());
        async move {
            match change_password(c, n, k).await {
                Ok(()) => browser::hard_navigate("/"),
                Err(e) => error.set(Some(e.message(lang))),
            }
        }
    });
    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        submit.dispatch((current.get(), new.get(), confirm.get()));
    };
    let forced = move || {
        session
            .get()
            .and_then(Result::ok)
            .and_then(|i| i.user)
            .is_some_and(|u| u.must_change_password)
    };

    view! {
        <div class="narrow">
            <Card title=t.pw_title>
                <Transition fallback=|| ()>
                    {move || forced().then(|| view! { <p class="info-box">{t.pw_forced}</p> })}
                </Transition>
                <form class="form" on:submit=on_submit>
                    <ErrorBox message=Signal::derive(move || error.get())/>
                    <label>{t.current_password}<input type="password" autocomplete="current-password" required bind:value=current/></label>
                    <label>{t.new_password}<input type="password" autocomplete="new-password" minlength="8" required bind:value=new/></label>
                    <label>{t.confirm_password}<input type="password" autocomplete="new-password" minlength="8" required bind:value=confirm/></label>
                    <button class="button" type="submit" disabled=move || submit.pending().get()>{t.save}</button>
                </form>
            </Card>
        </div>
    }
}
