//! The student's page: the list of lessons, then a lesson with its examples and
//! exercises.
//!
//! Following the resource rule (docs/src/architecture.md), the only resource — the
//! student's settings and progress — is created at the top of [`GdscriptPage`] and never
//! refetched: after each check, the progress is updated in place from the server's answer,
//! so the editors keep their content.

use crate::MANIFEST;
use crate::api::{Overview, submit_exercise};
use crate::editor::{CodeEditor, code_lines};
use crate::progress::StudentProgress;
use crate::settings::GdSettings;
use crate::texts::{Texts, texts};
use crate::widgets::{CodeExample, RunOutput, check_list, rich_text};
use jt_gdscript_engine::course::Block;
use jt_gdscript_engine::{Exercise, LESSONS, Report, run_program};
use jt_tool_api::ui::{ErrorBox, ProgressBar};
use jt_tool_api::{AppError, Lang, use_lang};
use leptos::prelude::*;

/// The tutorial's student page.
#[component]
pub fn GdscriptPage() -> impl IntoView {
    let lang = use_lang();
    let t = texts(lang);
    let data = Resource::new(|| (), |()| crate::api::my_overview());
    view! {
        <div class="tool tool-gdscript">
            <h1>{MANIFEST.icon} " " {MANIFEST.name.get(lang)}</h1>
            <Transition fallback=move || view! { <p class="muted">{t.loading}</p> }>
                {move || Suspend::new(async move { course(data.await, t, lang) })}
            </Transition>
        </div>
    }
}

fn course(data: Result<Overview, AppError>, t: &'static Texts, lang: Lang) -> AnyView {
    let data = match data {
        Ok(d) => d,
        Err(e) => return view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
    };
    let settings = StoredValue::new(data.settings);
    let current = data.progress.current_lesson();
    let progress = RwSignal::new(data.progress);
    // The lesson shown; `None`: the list of lessons.
    let lesson = RwSignal::new(None::<usize>);
    let open = move |i: usize| {
        lesson.set(Some(i));
        scroll_to_top();
    };

    let list = move || {
        let items = LESSONS
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let unlocked = settings.with_value(|s| s.lesson_open(i));
                let score = move || progress.with(|p| p.lesson_score(l));
                let label = format!("{}. {}", i + 1, l.title.get(t.fr));
                view! {
                    <li class="gd-lesson-item" class:locked=!unlocked class:current=i == current>
                        {if unlocked {
                            view! { <button class="link-button" on:click=move |_| open(i)>{label}</button> }.into_any()
                        } else {
                            view! { <span title=t.locked>"🔒 " {label}</span> }.into_any()
                        }}
                        <span class="gd-lesson-score" class:complete=move || { let (d, n) = score(); d == n }>
                            {move || { let (d, n) = score(); format!("{d}/{n}") }}
                        </span>
                        {(i == current && unlocked).then(|| view! { <span class="gd-badge">{t.start_here}</span> })}
                    </li>
                }
            })
            .collect_view();
        view! {
            <p>{t.intro}</p>
            <ProgressBar value=progress.with(StudentProgress::completion)/>
            <h2>{t.lessons}</h2>
            <ol class="gd-lessons">{items}</ol>
        }
    };

    view! {
        {move || match lesson.get() {
            None => list().into_any(),
            Some(i) => view! { <LessonView index=i progress settings=settings.get_value() lesson t/> }.into_any(),
        }}
    }
    .into_any()
}

fn scroll_to_top() {
    #[cfg(feature = "hydrate")]
    window().scroll_to_with_x_and_y(0.0, 0.0);
}

/// One lesson: its explanations, then its exercises.
#[component]
fn LessonView(
    index: usize,
    progress: RwSignal<StudentProgress>,
    settings: GdSettings,
    lesson: RwSignal<Option<usize>>,
    t: &'static Texts,
) -> impl IntoView {
    let l = &LESSONS[index];
    let body = l
        .body
        .iter()
        .map(|b| match b {
            Block::P(text) => view! { <p>{rich_text(text.get(t.fr))}</p> }.into_any(),
            Block::Tip(text) => {
                view! { <p class="gd-tip">"💡 " {rich_text(text.get(t.fr))}</p> }.into_any()
            }
            Block::Code(code) => view! { <CodeExample code t/> }.into_any(),
        })
        .collect_view();
    let exercises = l
        .exercises
        .iter()
        .enumerate()
        .map(|(n, ex)| view! { <ExerciseView ex number=n + 1 progress settings=settings t/> })
        .collect_view();
    let all_done = move || {
        progress.with(|p| {
            let (d, n) = p.lesson_score(l);
            d == n
        })
    };
    let go = move |i: usize| {
        lesson.set(Some(i));
        scroll_to_top();
    };
    let has_next = index + 1 < LESSONS.len() && settings.lesson_open(index + 1);
    view! {
        <nav class="gd-nav">
            <button class="link-button" on:click=move |_| lesson.set(None)>{format!("← {}", t.lessons)}</button>
        </nav>
        <article class="gd-lesson card">
            <h2>{format!("{} {} · {}", t.lesson, index + 1, l.title.get(t.fr))}</h2>
            {body}
        </article>
        {exercises}
        {move || all_done().then(|| view! { <p class="gd-success">{t.all_done}</p> })}
        <nav class="gd-nav gd-nav-bottom">
            {(index > 0).then(|| view! { <button class="button secondary" on:click=move |_| go(index - 1)>{t.previous}</button> })}
            {has_next.then(|| view! { <button class="button" on:click=move |_| go(index + 1)>{t.next}</button> })}
        </nav>
    }
}

/// One exercise: the goal, the editor, the buttons and the results.
#[component]
fn ExerciseView(
    ex: &'static Exercise,
    number: usize,
    progress: RwSignal<StudentProgress>,
    settings: GdSettings,
    t: &'static Texts,
) -> impl IntoView {
    let initial = progress.with_untracked(|p| {
        p.get(ex.id)
            .map(|s| s.last_code.clone())
            .filter(|c| !c.trim().is_empty())
            .unwrap_or_else(|| ex.starter.to_string())
    });
    let code = RwSignal::new(initial);
    // The latest run or check, and whether it was a check (with outcomes to colour).
    let report = RwSignal::new(None::<(Report, bool)>);
    let hints = RwSignal::new(0usize);
    let show_solution = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let ghost = ex
        .turtle
        .then(|| run_program(ex.solution).drawing.unwrap_or_default());
    let ghost = StoredValue::new(ghost);

    let error_line = Signal::derive(move || {
        report.with(|r| {
            r.as_ref()
                .and_then(|(r, _)| r.error.as_ref())
                .map(|e| e.span.line as usize)
                .filter(|l| *l > 0)
        })
    });
    let run = move |_| {
        report.set(Some((run_program(&code.get_untracked()), false)));
        error.set(None);
    };
    let check = Action::new(move |code: &String| {
        let code = code.clone();
        async move {
            match submit_exercise(ex.id.to_string(), code.clone()).await {
                Ok(r) => {
                    let passed = r.passed;
                    progress.update(|p| {
                        p.exercises.entry(ex.id.to_string()).or_default().record(
                            passed,
                            code,
                            now(),
                        );
                    });
                    report.set(Some((r, true)));
                    error.set(None);
                }
                Err(e) => error.set(Some(e.message(if t.fr { Lang::Fr } else { Lang::En }))),
            }
        }
    });
    let reset = move |_| {
        if confirm(t.reset_confirm) {
            code.set(ex.starter.to_string());
            report.set(None);
        }
    };
    let passed = move || progress.with(|p| p.passed(ex.id));
    let solution_allowed = move || {
        passed()
            || progress.with(|p| settings.solution_visible(p.get(ex.id).map_or(0, |s| s.failures)))
    };

    let hint_list = move || {
        ex.hints[..hints.get().min(ex.hints.len())]
            .iter()
            .map(|h| view! { <li>{rich_text(h.get(t.fr))}</li> })
            .collect_view()
    };
    let hint_button = move || {
        let shown = hints.get();
        (settings.show_hints && shown < ex.hints.len()).then(|| {
            let label = if shown == 0 { t.hint } else { t.more_hint };
            view! { <button class="link-button" on:click=move |_| hints.update(|h| *h += 1)>{"💡 "}{label}</button> }
        })
    };
    let outcome = move || {
        report.get().map(|(r, was_check)| {
            let banner = was_check.then(|| {
                if r.passed {
                    view! { <p class="gd-success">{t.passed}</p> }.into_any()
                } else {
                    view! { <p class="warning">{t.not_passed}</p> }.into_any()
                }
            });
            view! { {banner} <RunOutput report=r t ghost=ghost.get_value()/> }
        })
    };
    let checks = move || {
        report.with(|r| {
            let outcomes = r
                .as_ref()
                .filter(|(_, c)| *c)
                .map(|(r, _)| r.checks.as_slice());
            check_list(ex.checks, outcomes, t)
        })
    };

    view! {
        <section class="gd-exercise card" class:passed=passed>
            <h3>
                {format!("{} {number} · {}", t.exercise, ex.title.get(t.fr))}
                {move || passed().then(|| view! { <span class="gd-badge ok">{format!("✓ {}", t.done)}</span> })}
            </h3>
            <p>{rich_text(ex.goal.get(t.fr))}</p>
            <CodeEditor code error_line label=t.editor_label/>
            <p class="muted small">{t.editor_help}</p>
            <div class="actions">
                <button class="button secondary" on:click=run>{t.run}</button>
                <button class="button" disabled=move || check.pending().get()
                    on:click=move |_| { check.dispatch(code.get_untracked()); }>
                    {move || if check.pending().get() { t.checking } else { t.check }}
                </button>
                <button class="link-button" on:click=reset>{t.reset}</button>
            </div>
            <ErrorBox message=error/>
            <div class="gd-checks">
                <h4>{t.checks}</h4>
                <ul>{checks}</ul>
            </div>
            {outcome}
            <ul class="gd-hints">{hint_list}</ul>
            <div class="actions">
                {hint_button}
                {move || solution_allowed().then(|| view! {
                    <button class="link-button" on:click=move |_| show_solution.update(|s| *s = !*s)>
                        {move || if show_solution.get() { t.hide_solution } else { t.solution }}
                    </button>
                })}
            </div>
            {move || (show_solution.get() && solution_allowed()).then(|| view! {
                <pre class="gd-highlight gd-static">{code_lines(ex.solution, None)}</pre>
            })}
        </section>
    }
}

/// Unix time in seconds, for the progress updated in place (the server keeps its own).
fn now() -> i64 {
    #[cfg(feature = "hydrate")]
    {
        (js_sys_now() / 1000.0) as i64
    }
    #[cfg(not(feature = "hydrate"))]
    {
        0
    }
}

#[cfg(feature = "hydrate")]
fn js_sys_now() -> f64 {
    leptos::prelude::window()
        .performance()
        .map_or(0.0, |p| p.time_origin() + p.now())
}

/// Asks the user to confirm (always yes outside the browser, where it is never called).
fn confirm(message: &str) -> bool {
    #[cfg(feature = "hydrate")]
    {
        window().confirm_with_message(message).unwrap_or(false)
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = message;
        true
    }
}
