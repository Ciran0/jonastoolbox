//! Teacher dashboard: list of classes and a form to create one.

use crate::api::{CreateClass, get_dashboard};
use crate::i18n::use_texts;
use jt_tool_api::ui::{Card, ErrorBox};
use jt_tool_api::use_lang;
use leptos::form::ActionForm;
use leptos::prelude::*;

/// `/teacher` (teachers only; enforced by the page guard and by every server function).
#[component]
pub fn DashboardPage() -> impl IntoView {
    let t = use_texts();
    let lang = use_lang();
    let create = ServerAction::<CreateClass>::new();
    let data = Resource::new(move || create.version().get(), |_| get_dashboard());
    let create_error = Signal::derive(move || {
        create
            .value()
            .get()
            .and_then(Result::err)
            .map(|e| e.message(lang))
    });

    view! {
        <h1>{t.classes_title}</h1>
        <Transition fallback=move || view! { <p class="muted">{t.loading}</p> }>
            {move || {
                Suspend::new(async move { match data.await {
                    Ok(d) => view! {
                        {d.classes.is_empty().then(|| view! { <p class="muted">{t.no_classes}</p> })}
                        <ul class="class-list">
                            {d.classes.into_iter().map(|c| view! {
                                <li class:archived=c.class.archived>
                                    <a href=format!("/teacher/classes/{}", c.class.id.0)>{c.class.name}</a>
                                    <span class="muted">{format!(" · {} · {} {}", c.class.school_year, c.student_count, t.students_count)}</span>
                                    {c.class.archived.then(|| view! { " " <span class="badge">{t.archived}</span> })}
                                </li>
                            }).collect_view()}
                        </ul>
                        <Card title=t.create_class>
                            <ActionForm action=create attr:class="form inline">
                                <label>{t.class_name}<input name="name" maxlength="80" required/></label>
                                <label>{t.school_year}<input name="school_year" value=d.default_school_year pattern="[0-9]{4}-[0-9]{4}" required/></label>
                                <button class="button" type="submit">{t.create_class}</button>
                            </ActionForm>
                            <ErrorBox message=create_error/>
                        </Card>
                    }.into_any(),
                    Err(e) => view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
                }})
            }}
        </Transition>
    }
}
