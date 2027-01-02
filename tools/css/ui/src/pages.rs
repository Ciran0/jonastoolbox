//! The student's page: lessons, battles and playground, each under its tab.
//!
//! Following the resource rule (docs/src/architecture.md), the only resource — the
//! student's settings and progress — is created at the top of [`CssPage`] and never
//! refetched: after each submission, the progress is updated in place from the server's
//! answer, so the editors keep their content.

use crate::MANIFEST;
use crate::api::{Overview, submit_exercise};
use crate::battles::Battles;
use crate::editor::{CodeEditor, code_lines};
use crate::preview::{Comparison, Preview, analyse, model_picture, rested};
use crate::progress::StudentProgress;
use crate::settings::CssSettings;
use crate::texts::{Texts, texts};
use crate::widgets::{CodeExample, Problems, check_list, percent, rich_text, wrong_lines};
use jt_css_engine::check;
use jt_css_engine::course::{Block, Exercise, LESSONS};
use jt_tool_api::ui::{ErrorBox, ProgressBar};
use jt_tool_api::{AppError, Lang, use_lang};
use leptos::prelude::*;
use std::collections::HashMap;

/// Code written and not submitted yet, by exercise or battle id: changing tab or lesson
/// does not lose it.
pub type Drafts = StoredValue<HashMap<&'static str, String>>;

/// The tool's student page.
#[component]
pub fn CssPage() -> impl IntoView {
    let lang = use_lang();
    let t = texts(lang);
    let data = Resource::new(|| (), |()| crate::api::my_overview());
    view! {
        <div class="tool tool-css">
            <h1>{MANIFEST.icon} " " {MANIFEST.name.get(lang)}</h1>
            <Transition fallback=move || view! { <p class="muted">{t.loading}</p> }>
                {move || Suspend::new(async move { workshop(data.await, t, lang) })}
            </Transition>
        </div>
    }
}

/// The tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Lessons,
    Battles,
    Playground,
}

fn workshop(data: Result<Overview, AppError>, t: &'static Texts, lang: Lang) -> AnyView {
    let data = match data {
        Ok(d) => d,
        Err(e) => return view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
    };
    let settings = data.settings;
    let current = data.progress.current_lesson();
    let progress = RwSignal::new(data.progress);
    let drafts: Drafts = StoredValue::new(HashMap::new());
    let tab = RwSignal::new(Tab::Lessons);
    let playground = RwSignal::new(jt_css_engine::battles::STARTER.to_string());
    let button = move |me: Tab, label: &'static str| {
        view! {
            <button type="button" aria-pressed=move || (tab.get() == me).to_string()
                on:click=move |_| tab.set(me)>{label}</button>
        }
    };
    view! {
        <nav class="web-tabs">
            {button(Tab::Lessons, t.tab_lessons)}
            {button(Tab::Battles, t.tab_battles)}
            {button(Tab::Playground, t.tab_playground)}
        </nav>
        {move || match tab.get() {
            Tab::Lessons => view! { <Lessons settings current progress drafts t/> }.into_any(),
            Tab::Battles if settings.battles => view! { <Battles progress drafts t/> }.into_any(),
            Tab::Battles => view! { <p class="muted">"🔒 " {t.battles_closed}</p> }.into_any(),
            Tab::Playground => view! { <Playground code=playground t/> }.into_any(),
        }}
    }
    .into_any()
}

/// Goes back to the top of the page, when its content changes.
pub fn scroll_to_top() {
    #[cfg(feature = "hydrate")]
    window().scroll_to_with_x_and_y(0.0, 0.0);
}

/// An editor and its result, without instructions.
#[component]
fn Playground(code: RwSignal<String>, t: &'static Texts) -> impl IntoView {
    let calm = rested(code);
    let analysis = analyse(calm, false, RwSignal::new(None));
    view! {
        <p>{t.playground_intro}</p>
        <section class="card web-work">
            <div>
                <CodeEditor code wrong=wrong_lines(analysis) label=t.editor_label/>
                <p class="muted small">{t.editor_help}</p>
            </div>
            <div>
                <div class="web-stage tall"><Preview code=calm drawing=false title=t.result_title/></div>
                <Problems analysis t/>
            </div>
        </section>
    }
}

/// The list of lessons, or the lesson opened.
#[component]
fn Lessons(
    settings: CssSettings,
    current: usize,
    progress: RwSignal<StudentProgress>,
    drafts: Drafts,
    t: &'static Texts,
) -> impl IntoView {
    // The lesson shown; `None`: the list of lessons.
    let lesson = RwSignal::new(None::<usize>);
    let item = move |i: usize| {
        let l = &LESSONS[i];
        let unlocked = settings.lesson_open(i);
        let score = move || progress.with(|p| p.lesson_score(l));
        let label = format!("{}. {}", i + 1, l.title.get(t.fr));
        let open = move |_| {
            lesson.set(Some(i));
            scroll_to_top();
        };
        view! {
            <li class="web-lesson-item" class:locked=!unlocked class:current=i == current>
                {if unlocked {
                    view! { <button class="link-button" on:click=open>{label}</button> }.into_any()
                } else {
                    view! { <span title=t.locked>"🔒 " {label}</span> }.into_any()
                }}
                {(i == current && unlocked).then(|| view! { <span class="web-badge">{t.start_here}</span> })}
                <span class="web-lesson-score" class:complete=move || { let (d, n) = score(); d == n }>
                    {move || { let (d, n) = score(); format!("{d}/{n}") }}
                </span>
            </li>
        }
    };
    let list = move || {
        let items = (0..LESSONS.len())
            .map(|i| {
                let new_part = i == 0 || LESSONS[i - 1].part != LESSONS[i].part;
                let part = new_part.then(
                    || view! { <li class="web-part">{LESSONS[i].part.title().get(t.fr)}</li> },
                );
                view! { {part} {item(i)} }
            })
            .collect_view();
        view! {
            <p>{t.intro}</p>
            <ProgressBar value=progress.with(StudentProgress::completion)/>
            <ol class="web-lessons">{items}</ol>
        }
    };
    move || match lesson.get() {
        None => list().into_any(),
        Some(i) => view! { <LessonView index=i progress settings lesson drafts t/> }.into_any(),
    }
}

/// One lesson: its explanations, then its exercises.
#[component]
fn LessonView(
    index: usize,
    progress: RwSignal<StudentProgress>,
    settings: CssSettings,
    lesson: RwSignal<Option<usize>>,
    drafts: Drafts,
    t: &'static Texts,
) -> impl IntoView {
    let l = &LESSONS[index];
    let body = l
        .body
        .iter()
        .map(|b| match b {
            Block::P(text) => view! { <p>{rich_text(text.get(t.fr))}</p> }.into_any(),
            Block::Tip(text) => {
                view! { <p class="web-tip">"💡 " {rich_text(text.get(t.fr))}</p> }.into_any()
            }
            Block::Code(code) => view! { <CodeExample code t/> }.into_any(),
        })
        .collect_view();
    let exercises = l
        .exercises
        .iter()
        .enumerate()
        .map(|(n, ex)| view! { <ExerciseView ex number=n + 1 progress settings drafts t/> })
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
        <nav>
            <button class="link-button" on:click=move |_| lesson.set(None)>{format!("← {}", t.tab_lessons)}</button>
        </nav>
        <article class="web-lesson card">
            <h2>{format!("{} {} · {}", t.lesson, index + 1, l.title.get(t.fr))}</h2>
            {body}
        </article>
        {exercises}
        {move || all_done().then(|| view! { <p class="web-success">{t.all_done}</p> })}
        <nav class="web-nav-bottom">
            {(index > 0).then(|| view! { <button class="button secondary" on:click=move |_| go(index - 1)>{t.previous}</button> })}
            {has_next.then(|| view! { <button class="button" on:click=move |_| go(index + 1)>{t.next}</button> })}
        </nav>
    }
}

/// The code to start from: what was being written, else the latest submitted, else the
/// starting code. What is written is kept in `drafts`.
pub fn draft(
    drafts: Drafts,
    id: &'static str,
    submitted: Option<String>,
    starter: &str,
) -> RwSignal<String> {
    let code = drafts
        .with_value(|d| d.get(id).cloned())
        .or(submitted.filter(|c| !c.trim().is_empty()))
        .unwrap_or_else(|| starter.to_string());
    let code = RwSignal::new(code);
    Effect::new(move |_| {
        let now = code.get();
        drafts.update_value(|d| {
            d.insert(id, now);
        });
    });
    code
}

/// One exercise: the goal, the editor, the result and the checks.
#[component]
fn ExerciseView(
    ex: &'static Exercise,
    number: usize,
    progress: RwSignal<StudentProgress>,
    settings: CssSettings,
    drafts: Drafts,
    t: &'static Texts,
) -> impl IntoView {
    let submitted = progress.with_untracked(|p| p.get(ex.id).map(|s| s.last_code.clone()));
    let code = draft(drafts, ex.id, submitted, ex.starter);
    let calm = rested(code);
    let drawing = ex.has_drawing();
    let model = if drawing {
        model_picture(ex.solution)
    } else {
        RwSignal::new(None)
    };
    let analysis = analyse(calm, drawing, model);
    // The goals follow the code; only a submission counts.
    let live = RwSignal::new(None::<check::Report>);
    Effect::new(move |_| live.set(Some(calm.with(|c| check::exercise(ex, c)))));
    let verdict = RwSignal::new(None::<bool>);
    Effect::new(move |_| {
        calm.track();
        verdict.set(None);
    });
    let hints = RwSignal::new(0usize);
    let show_solution = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);

    let submit = Action::new(move |code: &String| {
        let code = code.clone();
        async move {
            match submit_exercise(ex.id.to_string(), code.clone()).await {
                Ok(r) => {
                    progress.update(|p| p.add_exercise(ex.id, r.passed, code, now()));
                    verdict.set(Some(r.passed));
                    error.set(None);
                }
                Err(e) => error.set(Some(e.message(t.lang()))),
            }
        }
    });
    let reset = move |_| {
        if confirm(t.reset_confirm) {
            code.set(ex.starter.to_string());
        }
    };
    let passed = Memo::new(move |_| progress.with(|p| p.passed(ex.id)));
    let solution_allowed = move || {
        passed.get()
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
    let outcome = move || match verdict.get() {
        Some(true) => Some(view! { <p class="web-success">{t.passed}</p> }.into_any()),
        Some(false) => Some(view! { <p class="warning">{t.not_passed}</p> }.into_any()),
        None if !passed.get() && live.with(|l| l.as_ref().is_some_and(|l| l.passed)) => {
            Some(view! { <p class="web-ok">{t.ready}</p> }.into_any())
        }
        None => None,
    };
    let result = if drawing {
        view! { <Comparison code=calm model t/> }.into_any()
    } else {
        view! {
            <div class="web-stage"><Preview code=calm drawing=false title=t.result_title/></div>
        }
        .into_any()
    };

    view! {
        <section class="web-exercise card" class:passed=move || passed.get()>
            <h3>
                {format!("{} {number} · {}", t.exercise, ex.title.get(t.fr))}
                {move || passed.get().then(|| view! { <span class="web-badge ok">{format!("✓ {}", t.done)}</span> })}
            </h3>
            <p>{rich_text(ex.goal.get(t.fr))}</p>
            <div class="web-work">
                <div>
                    <CodeEditor code wrong=wrong_lines(analysis) label=t.editor_label/>
                    <p class="muted small">{t.editor_help}</p>
                    <Problems analysis t/>
                    <div class="web-checks">
                        <h4>{t.checks}</h4>
                        <ul>{move || live.with(|l| check_list(ex.checks, l.as_ref().map(|l| &l.checks[..]), t))}</ul>
                        {move || analysis.with(|a| a.similarity).map(|s| view! {
                            <p>{t.similarity} <strong>{percent(s, t.fr)}</strong></p>
                        })}
                    </div>
                    {outcome}
                    <div class="actions">
                        <button class="button" disabled=move || submit.pending().get()
                            on:click=move |_| { submit.dispatch(code.get_untracked()); }>
                            {move || if submit.pending().get() { t.checking } else { t.check }}
                        </button>
                        <button class="link-button" on:click=reset>{t.reset}</button>
                        {hint_button}
                        {move || solution_allowed().then(|| view! {
                            <button class="link-button" on:click=move |_| show_solution.update(|s| *s = !*s)>
                                {move || if show_solution.get() { t.hide_solution } else { t.solution }}
                            </button>
                        })}
                    </div>
                    <ErrorBox message=error/>
                    <ul class="web-hints">{hint_list}</ul>
                    {move || (show_solution.get() && solution_allowed()).then(|| view! {
                        <pre class="web-highlight web-static">{code_lines(ex.solution, &[])}</pre>
                    })}
                </div>
                <div>{result}</div>
            </div>
        </section>
    }
}

/// Unix time in seconds, for the progress updated in place (the server keeps its own).
pub fn now() -> i64 {
    #[cfg(feature = "hydrate")]
    {
        let ms = window()
            .performance()
            .map_or(0.0, |p| p.time_origin() + p.now());
        (ms / 1000.0) as i64
    }
    #[cfg(not(feature = "hydrate"))]
    {
        0
    }
}

/// Asks the user to confirm (always yes outside the browser, where it is never called).
pub fn confirm(message: &str) -> bool {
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
