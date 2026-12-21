//! `/teacher/classes/:id`: one class — tool access, students, accounts, progress.

use crate::api::{
    ClassDetail, Credentials, ProgressGrid, add_students, class_progress, delete_student,
    get_class_detail, remove_student, rename_class, reset_student_password, set_class_archived,
    set_student_active, set_tool_access,
};
use crate::browser;
use crate::components::cards::CredentialCards;
use crate::i18n::{Texts, format_date, use_texts};
use jt_core::{ClassId, Lang, UserId};
use jt_tool_api::ui::{Card, ErrorBox, ProgressBar};
use jt_tool_api::{AppError, use_lang};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

/// Something the teacher can do to one student.
#[derive(Debug, Clone, Copy)]
enum StudentOp {
    Reset(UserId),
    SetActive(UserId, bool),
    Remove(UserId),
    Delete(UserId),
}

/// Shared state of the page, passed to the section components.
#[derive(Clone, Copy)]
struct Ctx {
    class_id: Memo<Option<ClassId>>,
    /// Bumped after every change to reload the data.
    refresh: RwSignal<u32>,
    error: RwSignal<Option<String>>,
    cards: RwSignal<Vec<Credentials>>,
    lang: Lang,
    t: &'static Texts,
}

impl Ctx {
    /// Reloads the page data on success, shows the error otherwise.
    fn done(&self, result: Result<(), AppError>) {
        match result {
            Ok(()) => {
                self.error.set(None);
                self.refresh.update(|n| *n += 1);
            }
            Err(e) => self.error.set(Some(e.message(self.lang))),
        }
    }

    fn id(&self) -> Result<ClassId, AppError> {
        self.class_id.get_untracked().ok_or(AppError::NotFound)
    }
}

/// The class page (teachers only; enforced by the page guard and by every server function).
///
/// Resources are created here, at the top of the page, and passed down: Leptos may render
/// `<Suspense>` content twice on the server, so sections must not create resources.
#[component]
pub fn ClassPage() -> impl IntoView {
    let params = use_params_map();
    let ctx = Ctx {
        class_id: Memo::new(move |_| {
            params.with(|p| p.get("id").and_then(|s| s.parse().ok()).map(ClassId))
        }),
        refresh: RwSignal::new(0),
        error: RwSignal::new(None),
        cards: RwSignal::new(Vec::new()),
        lang: use_lang(),
        t: use_texts(),
    };
    let lang = ctx.lang;
    let detail = Resource::new(
        move || (ctx.class_id.get(), ctx.refresh.get()),
        move |(id, _)| async move {
            match id {
                Some(id) => get_class_detail(id, lang).await,
                None => Err(AppError::NotFound),
            }
        },
    );
    let grid = Resource::new(
        move || (ctx.class_id.get(), ctx.refresh.get()),
        move |(id, _)| async move {
            match id {
                Some(id) => class_progress(id, lang).await,
                None => Err(AppError::NotFound),
            }
        },
    );

    view! {
        <p><a href="/teacher">"← " {ctx.t.classes_title}</a></p>
        <ErrorBox message=Signal::derive(move || ctx.error.get())/>
        <CredentialCards cards=ctx.cards/>
        <Transition fallback=move || view! { <p class="muted">{ctx.t.loading}</p> }>
            {move || {
                Suspend::new(async move { match detail.await {
                    Ok(d) => view! {
                        <ClassHeader ctx detail=d.clone()/>
                        <ToolAccessSection ctx detail=d.clone()/>
                        <StudentsSection ctx detail=d/>
                        <AddStudentsSection ctx/>
                        <ProgressSection ctx grid/>
                    }.into_any(),
                    Err(e) => view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
                }})
            }}
        </Transition>
    }
}

/// Name, year, rename form and archive button.
#[component]
fn ClassHeader(ctx: Ctx, detail: ClassDetail) -> impl IntoView {
    let t = ctx.t;
    let class = detail.class;
    let name = RwSignal::new(class.name.clone());
    let year = RwSignal::new(class.school_year.clone());
    let archived = class.archived;

    let rename = Action::new(move |(n, y): &(String, String)| {
        let (n, y) = (n.clone(), y.clone());
        async move {
            let r = match ctx.id() {
                Ok(id) => rename_class(id, n, y).await,
                Err(e) => Err(e),
            };
            ctx.done(r);
        }
    });
    let archive = Action::new(move |flag: &bool| {
        let flag = *flag;
        async move {
            let r = match ctx.id() {
                Ok(id) => set_class_archived(id, flag).await,
                Err(e) => Err(e),
            };
            ctx.done(r);
        }
    });

    view! {
        <h1>
            {class.name.clone()} <span class="muted">{format!(" {}", class.school_year)}</span>
            {archived.then(|| view! { " " <span class="badge">{t.archived}</span> })}
        </h1>
        <details class="card">
            <summary>{t.rename}</summary>
            <form class="form inline" on:submit=move |ev: leptos::ev::SubmitEvent| {
                ev.prevent_default();
                rename.dispatch((name.get(), year.get()));
            }>
                <label>{t.class_name}<input maxlength="80" required bind:value=name/></label>
                <label>{t.school_year}<input pattern="[0-9]{4}-[0-9]{4}" required bind:value=year/></label>
                <button class="button" type="submit">{t.save}</button>
            </form>
            <p>
                <button class="button secondary" on:click=move |_| { archive.dispatch(!archived); }>
                    {if archived { t.restore } else { t.archive }}
                </button>
            </p>
        </details>
    }
}

/// One checkbox per registered tool.
#[component]
fn ToolAccessSection(ctx: Ctx, detail: ClassDetail) -> impl IntoView {
    let t = ctx.t;
    let toggle = Action::new(move |(tool, enabled): &(String, bool)| {
        let (tool, enabled) = (tool.clone(), *enabled);
        async move {
            let r = match ctx.id() {
                Ok(id) => set_tool_access(id, tool, enabled).await,
                Err(e) => Err(e),
            };
            ctx.done(r);
        }
    });
    view! {
        <Card title=t.tools_title>
            <p class="muted">{t.tools_hint}</p>
            <ul class="tool-access">
                {detail.tools.into_iter().map(|tool| {
                    let id = tool.id.clone();
                    view! {
                        <li>
                            <label>
                                <input type="checkbox" prop:checked=tool.enabled on:change=move |ev| {
                                    toggle.dispatch((id.clone(), event_target_checked(&ev)));
                                }/>
                                " " {tool.icon} " " {tool.name}
                            </label>
                        </li>
                    }
                }).collect_view()}
            </ul>
        </Card>
    }
}

/// Table of students with account actions.
#[component]
fn StudentsSection(ctx: Ctx, detail: ClassDetail) -> impl IntoView {
    let t = ctx.t;
    let op = Action::new(move |op: &StudentOp| {
        let op = *op;
        async move {
            let r = match op {
                StudentOp::Reset(s) => reset_student_password(s)
                    .await
                    .map(|c| ctx.cards.set(vec![c])),
                StudentOp::SetActive(s, a) => set_student_active(s, a).await,
                StudentOp::Remove(s) => match ctx.id() {
                    Ok(id) => remove_student(id, s).await,
                    Err(e) => Err(e),
                },
                StudentOp::Delete(s) => delete_student(s).await,
            };
            ctx.done(r);
        }
    });
    let ask = move |message: &'static str, action: StudentOp| {
        if browser::confirm(message) {
            op.dispatch(action);
        }
    };

    let empty = detail.students.is_empty();
    let rows = detail.students.into_iter().map(|s| {
        let id = s.id;
        let active = s.is_active;
        view! {
            <tr class:inactive=!active>
                <td>{s.display_name}</td>
                <td><code>{s.username}</code></td>
                <td>{s.last_login_at.map(format_date).unwrap_or_else(|| t.never.to_string())}</td>
                <td>{if active { t.active } else { t.inactive }}</td>
                <td class="actions">
                    <button class="link-button" on:click=move |_| ask(t.confirm_reset, StudentOp::Reset(id))>{t.reset_password}</button>
                    <button class="link-button" on:click=move |_| { op.dispatch(StudentOp::SetActive(id, !active)); }>
                        {if active { t.deactivate } else { t.activate }}
                    </button>
                    <a class="link-button" href=format!("/export/student/{}", id.0) rel="external" download>{t.export}</a>
                    <button class="link-button" on:click=move |_| ask(t.confirm_remove, StudentOp::Remove(id))>{t.remove_from_class}</button>
                    <button class="link-button danger" on:click=move |_| ask(t.confirm_delete, StudentOp::Delete(id))>{t.delete}</button>
                </td>
            </tr>
        }
    }).collect_view();

    view! {
        <Card title=t.students_title>
            {empty.then(|| view! { <p class="muted">{t.no_students}</p> })}
            <table class="table">
                <thead><tr>
                    <th>{t.col_name}</th><th>{t.col_username}</th><th>{t.col_last_login}</th>
                    <th>{t.col_status}</th><th>{t.col_actions}</th>
                </tr></thead>
                <tbody>{rows}</tbody>
            </table>
        </Card>
    }
}

/// Textarea of names → new accounts and login cards.
#[component]
fn AddStudentsSection(ctx: Ctx) -> impl IntoView {
    let t = ctx.t;
    let names = RwSignal::new(String::new());
    let add = Action::new(move |text: &String| {
        let text = text.clone();
        async move {
            let r = match ctx.id() {
                Ok(id) => add_students(id, text).await.map(|created| {
                    ctx.cards.set(created);
                    names.set(String::new());
                }),
                Err(e) => Err(e),
            };
            ctx.done(r);
        }
    });
    view! {
        <Card title=t.add_students_title>
            <p class="muted">{t.add_students_hint}</p>
            <form class="form" on:submit=move |ev: leptos::ev::SubmitEvent| {
                ev.prevent_default();
                add.dispatch(names.get());
            }>
                <textarea rows="6" placeholder="Léa Dupont\nNoah Peeters" bind:value=names></textarea>
                <button class="button" type="submit" disabled=move || add.pending().get()>{t.add_students_button}</button>
            </form>
        </Card>
    }
}

/// Students × enabled tools grid of progress summaries.
#[component]
fn ProgressSection(ctx: Ctx, grid: Resource<Result<ProgressGrid, AppError>>) -> impl IntoView {
    let t = ctx.t;
    let lang = ctx.lang;
    view! {
        <Card title=t.progress_title>
            <Transition fallback=move || view! { <p class="muted">{t.loading}</p> }>
                {move || Suspend::new(async move { match grid.await {
                    Ok(g) => progress_table(g, ctx.class_id.get_untracked(), t).into_any(),
                    Err(e) => view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
                }})}
            </Transition>
        </Card>
    }
}

fn progress_table(grid: ProgressGrid, class: Option<ClassId>, t: &'static Texts) -> impl IntoView {
    if grid.tools.is_empty() {
        return view! { <p class="muted">{t.progress_empty}</p> }.into_any();
    }
    view! {
        <table class="table progress-table">
            <thead><tr>
                <th>{t.col_name}</th>
                {grid.tools.into_iter().map(|tool| {
                    let label = format!("{} {}", tool.icon, tool.name);
                    match class.filter(|_| tool.has_view) {
                        Some(c) => view! {
                            <th><a href=format!("/teacher/classes/{}/t/{}", c.0, tool.id)>{label}</a>
                                <div class="small"><a href=format!("/teacher/classes/{}/t/{}", c.0, tool.id)>{t.details}</a></div></th>
                        }.into_any(),
                        None => view! { <th>{label}</th> }.into_any(),
                    }
                }).collect_view()}
            </tr></thead>
            <tbody>
                {grid.rows.into_iter().map(|row| view! {
                    <tr>
                        <td>{row.student}</td>
                        {row.cells.into_iter().map(|cell| view! {
                            <td>
                                {cell.headline.unwrap_or_else(|| "—".to_string())}
                                {cell.completion.map(|c| view! { <ProgressBar value=c/> })}
                                {cell.last_activity.map(|at| view! { <div class="muted small">{format_date(at)}</div> })}
                            </td>
                        }).collect_view()}
                    </tr>
                }).collect_view()}
            </tbody>
        </table>
    }
    .into_any()
}
