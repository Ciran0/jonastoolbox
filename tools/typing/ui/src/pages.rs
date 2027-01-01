//! The student's pages: the list of lessons, and the lesson player.
//!
//! Following the resource rule (docs/src/architecture.md), the only resource — the
//! student's progress — is created at the top of [`DactyloPage`]; the player uses actions.

use crate::MANIFEST;
use crate::api::{AttemptResult, LessonListData, my_progress, submit_lesson};
use crate::keyboard::Keyboard;
use crate::progress::StudentProgress;
use crate::speed::SpeedPage;
use crate::texts::{Texts, finger_name, lesson_title, star_string, texts, unit_name};
use jt_tool_api::ui::{ErrorBox, ProgressBar};
use jt_tool_api::{AppError, Lang, use_lang};
use jt_typing_engine::{BELGIAN_AZERTY, Keystroke, LESSONS, Outcome, Session, UNITS};
use leptos::prelude::*;

/// Dactylo's student page.
#[component]
pub fn DactyloPage() -> impl IntoView {
    let lang = use_lang();
    let t = texts(lang);
    let refresh = RwSignal::new(0u32);
    let progress = Resource::new(move || refresh.get(), |_| my_progress());
    let selected = RwSignal::new(None::<usize>);
    let speed = RwSignal::new(false);

    view! {
        <div class="tool tool-typing">
            <h1>{MANIFEST.icon} " " {MANIFEST.name.get(lang)}</h1>
            {move || selected.get().is_none().then(|| view! {
                <nav class="typing-tabs">
                    <button aria-pressed=move || (!speed.get()).to_string() on:click=move |_| speed.set(false)>{t.tab_lessons}</button>
                    <button aria-pressed=move || speed.get().to_string() on:click=move |_| speed.set(true)>{t.tab_speed}</button>
                </nav>
            })}
            {move || match selected.get() {
                None if speed.get() => view! { <SpeedPage progress refresh t lang/> }.into_any(),
                None => view! { <LessonList progress selected t lang/> }.into_any(),
                Some(index) => view! { <LessonPlayer index selected refresh t lang/> }.into_any(),
            }}
        </div>
    }
}

#[component]
fn LessonList(
    progress: Resource<Result<LessonListData, AppError>>,
    selected: RwSignal<Option<usize>>,
    t: &'static Texts,
    lang: Lang,
) -> impl IntoView {
    view! {
        <p>{t.intro}</p>
        <Transition fallback=move || view! { <p class="muted">{t.loading}</p> }>
            {move || Suspend::new(async move {
                match progress.await {
                    Ok(p) => lesson_cards(p.progress, p.all_unlocked, selected, t, lang).into_any(),
                    Err(e) => view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}

fn lesson_cards(
    p: StudentProgress,
    all_unlocked: bool,
    selected: RwSignal<Option<usize>>,
    t: &'static Texts,
    lang: Lang,
) -> impl IntoView {
    let total = LESSONS.len();
    let current = p.current_number();
    let summary = view! {
        <div class="typing-summary card">
            <div>
                <strong>{format!("{} {}/{total}", t.lessons_passed, p.passed)}</strong>
                <ProgressBar value=p.passed as f32 / total as f32/>
            </div>
            {p.recent_wpm.map(|w| view! {
                <div>{format!("{} {w:.0} {} · {:.0} %", t.level, t.wpm, p.recent_accuracy.unwrap_or(0.0) * 100.0)}</div>
            })}
            {p.current.is_some().then(|| view! {
                <button class="button" on:click=move |_| selected.set(Some(current - 1))>
                    {format!("{} {current}", t.continue_at)}
                </button>
            })}
        </div>
    };
    let units = UNITS
        .iter()
        .map(|unit| {
            let cards = LESSONS
                .iter()
                .enumerate()
                .filter(|(_, l)| l.unit == unit.id)
                .map(|(i, l)| {
                    let unlocked = all_unlocked || p.is_unlocked(i);
                    let stars = p.stars(l.id);
                    let title = lesson_title(l, i + 1, lang);
                    let class = if !unlocked {
                        "lesson-card locked"
                    } else if i + 1 == current {
                        "lesson-card current"
                    } else {
                        "lesson-card"
                    };
                    view! {
                        <button class=class disabled=!unlocked title=(!unlocked).then_some(t.locked)
                            on:click=move |_| selected.set(Some(i))>
                            <span class="lesson-title">{title}</span>
                            <span class="lesson-stars">{if unlocked { star_string(stars) } else { "🔒".to_string() }}</span>
                        </button>
                    }
                })
                .collect_view();
            view! {
                <section class="lesson-unit">
                    <h2>{unit_name(unit.id, lang)}</h2>
                    <div class="lesson-grid">{cards}</div>
                </section>
            }
        })
        .collect_view();
    view! { {summary} <p class="muted small">{t.star_rules}</p> {units} }
}

/// Plays one lesson: shows the text and the keyboard, listens to the keyboard, sends the
/// keystroke log to the server at the end.
#[component]
fn LessonPlayer(
    index: usize,
    selected: RwSignal<Option<usize>>,
    refresh: RwSignal<u32>,
    t: &'static Texts,
    lang: Lang,
) -> impl IntoView {
    let lesson = &LESSONS[index];
    let session = RwSignal::new(Session::new(lesson.text));
    let keys = StoredValue::new(Vec::<Keystroke>::new());
    let origin = StoredValue::new(None::<f64>);
    let dead = RwSignal::new(false);
    let wrong = RwSignal::new(false);
    let result = RwSignal::new(None::<AttemptResult>);
    let error = RwSignal::new(None::<String>);

    let submit = Action::new(move |_: &()| {
        let log = keys.get_value();
        async move {
            match submit_lesson(lesson.id.to_string(), log).await {
                Ok(r) => {
                    result.set(Some(r));
                    refresh.update(|n| *n += 1);
                }
                Err(e) => error.set(Some(e.message(lang))),
            }
        }
    });

    let restart = move || {
        session.set(Session::new(lesson.text));
        keys.set_value(Vec::new());
        origin.set_value(None);
        dead.set(false);
        wrong.set(false);
        result.set(None);
        error.set(None);
    };

    let handle = window_event_listener(leptos::ev::keydown, move |ev| {
        if session.with_untracked(Session::is_finished) {
            return;
        }
        // Ctrl/Cmd shortcuts are left to the browser. AltGr reports Ctrl+Alt on Windows,
        // so Ctrl together with Alt is still typing.
        if (ev.ctrl_key() && !ev.alt_key()) || ev.meta_key() {
            return;
        }
        let key = ev.key();
        if key == "Dead" {
            ev.prevent_default();
            dead.set(true);
            return;
        }
        let mut chars = key.chars();
        let (Some(ch), None) = (chars.next(), chars.next()) else {
            return; // Shift, Backspace, arrows…
        };
        ev.prevent_default(); // no page scrolling on space, no quick-find on ' or /
        dead.set(false);
        let now = ev.time_stamp();
        let start = origin.get_value().unwrap_or(now);
        origin.set_value(Some(start));
        let stroke = Keystroke {
            ch,
            at_ms: (now - start).max(0.0) as u32,
        };
        keys.update_value(|k| k.push(stroke));
        match session.try_update(|s| s.press(stroke)) {
            Some(Outcome::Wrong) => wrong.set(true),
            Some(Outcome::Finished) => {
                wrong.set(false);
                submit.dispatch(());
            }
            _ => wrong.set(false),
        }
    });
    on_cleanup(move || handle.remove());

    // The key(s) to press next: for `ê`, first `^` then `e`; Shift on the other hand.
    let next_stroke = Memo::new(move |_| {
        let ch = session.with(Session::expected)?;
        let strokes = BELGIAN_AZERTY.strokes(ch)?;
        let i = usize::from(dead.get() && strokes.len() > 1);
        strokes.get(i).copied()
    });
    let highlight = Signal::derive(move || {
        let Some(s) = next_stroke.get() else {
            return Vec::new();
        };
        let mut v = vec![s.key];
        if s.shift {
            v.extend(BELGIAN_AZERTY.shift_key_for(&s));
        }
        if s.altgr {
            v.extend(BELGIAN_AZERTY.altgr_key());
        }
        v
    });
    let finger_hint = move || {
        next_stroke.get().map(|s| {
            let finger = finger_name(BELGIAN_AZERTY.keys[s.key].finger, lang);
            let extra = if s.shift {
                " + ⇧"
            } else if s.altgr {
                " + AltGr"
            } else {
                ""
            };
            format!("{} {finger}{extra}", t.finger)
        })
    };

    let chars: Vec<char> = lesson.text.chars().collect();
    let text_view = move || {
        let pos = session.with(Session::position);
        let is_wrong = wrong.get();
        chars
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let class = match i.cmp(&pos) {
                    std::cmp::Ordering::Less => "tx-done",
                    std::cmp::Ordering::Equal if is_wrong => "tx-cur tx-wrong",
                    std::cmp::Ordering::Equal => "tx-cur",
                    std::cmp::Ordering::Greater => "tx-todo",
                };
                view! { <span class=class>{c.to_string()}</span> }
            })
            .collect_view()
    };

    let live = move || {
        let s = session.with(Session::stats);
        format!(
            "{} {:.0} · {} {:.0} % · {} {}",
            t.wpm,
            s.wpm,
            t.accuracy,
            s.accuracy * 100.0,
            t.errors,
            s.errors
        )
    };

    let result_view = move || {
        result.get().map(|r| {
            let passed = r.stars > 0;
            let has_next = passed && index + 1 < LESSONS.len();
            view! {
                <div class="typing-result card">
                    <div class="result-stars">{star_string(r.stars)}</div>
                    <p><strong>{if passed { t.passed } else { t.failed }}</strong></p>
                    <p>{format!("{} {:.0} · {} {:.0} % · {} {}", t.wpm, r.wpm, t.accuracy, r.accuracy * 100.0, t.errors, r.errors)}</p>
                    <div class="actions">
                        <button class="button secondary" on:click=move |_| restart()>{t.restart}</button>
                        {has_next.then(|| view! {
                            <button class="button" on:click=move |_| selected.set(Some(index + 1))>{t.next}</button>
                        })}
                    </div>
                </div>
            }
        })
    };

    view! {
        <p><button class="link-button" on:click=move |_| selected.set(None)>{t.back}</button></p>
        <h2>{lesson_title(lesson, index + 1, lang)} " · " {unit_name(lesson.unit, lang)}</h2>
        <ErrorBox message=Signal::derive(move || error.get())/>
        {move || if result.with(Option::is_some) {
            result_view().into_any()
        } else {
            view! {
                <p class="muted small">{if lesson.unit == "home" { t.home_hint } else { t.start_hint }}</p>
                <div class="typing-text" class:has-error=move || wrong.get()>{text_view.clone()}</div>
                <div class="typing-live">
                    <span>{live}</span>
                    <span class="finger-hint">{finger_hint}</span>
                    {move || submit.pending().get().then(|| view! { <span>{t.saving}</span> })}
                </div>
            }.into_any()
        }}
        <Keyboard highlight/>
    }
}
