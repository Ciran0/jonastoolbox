//! The end of an exercise: the answers go to the server, which grades them; its result is
//! shown with the stars won and what to review.

use crate::api::submit_exercise;
use crate::pages::{Screen, Shared};
use crate::texts as t;
use jt_computer_engine::{ACTIVITIES, Answers, Grade, subject_name};
use jt_tool_api::Lang;
use jt_tool_api::ui::ErrorBox;
use leptos::prelude::*;

/// Milliseconds since the page was opened (0 on the server, where nothing is timed).
pub fn now_ms() -> f64 {
    #[cfg(feature = "hydrate")]
    {
        web_sys::window()
            .and_then(|w| w.performance())
            .map_or(0.0, |p| p.now())
    }
    #[cfg(not(feature = "hydrate"))]
    {
        0.0
    }
}

/// A seed for the questions: the time of the click, in microseconds, is random enough.
pub fn new_seed() -> u32 {
    ((now_ms() * 1000.0) % f64::from(u32::MAX)) as u32
}

/// `★★☆`.
pub fn stars(n: u8) -> String {
    (1..=3).map(|i| if i <= n { '★' } else { '☆' }).collect()
}

/// Saves the answers as soon as it appears, then shows the result.
#[component]
pub fn Finished(
    /// Position of the exercise.
    index: usize,
    /// The seed of its questions.
    seed: u32,
    /// The answers.
    answers: Answers,
    /// When it was started (see [`now_ms`]).
    started: f64,
    /// The page's state.
    shared: Shared,
) -> impl IntoView {
    let fr = shared.fr;
    let lang = if fr { Lang::Fr } else { Lang::En };
    let activity = &ACTIVITIES[index];
    let duration = (now_ms() - started).max(0.0) as u32;
    let grade = RwSignal::new(None::<Grade>);
    let error = RwSignal::new(None::<String>);
    let answers = StoredValue::new(answers);
    let save = Action::new(move |(): &()| async move {
        error.set(None);
        match submit_exercise(activity.id.to_string(), seed, answers.get_value(), duration).await {
            Ok(g) => {
                shared
                    .progress
                    .update(|p| p.add(activity.id, g.stars, &g.missed));
                grade.set(Some(g));
            }
            Err(e) => error.set(Some(e.message(lang))),
        }
    });
    // Only reached after clicks, so never while rendering on the server.
    save.dispatch(());

    let next_open = move || {
        shared.progress.with(|p| {
            shared
                .settings
                .with_value(|s| s.activity_open(index + 1, p))
        })
    };
    view! {
        <div class="pc-result" role="status">
            {move || save.pending().get().then(|| view! { <p class="muted">{t::SAVING.get(fr)}</p> })}
            <ErrorBox message=error/>
            {move || error.get().is_some().then(|| view! {
                <button class="button" on:click=move |_| { save.dispatch(()); }>{t::RETRY_SAVE.get(fr)}</button>
            })}
            {move || grade.get().map(|g| {
                let review = (!g.missed.is_empty()).then(|| {
                    let items = g.missed.iter()
                        .filter_map(|id| subject_name(id))
                        .map(|n| view! { <li>{n.get(fr)}</li> })
                        .collect_view();
                    view! { <p><strong>{t::TO_REVIEW.get(fr)}</strong></p> <ul>{items}</ul> }
                });
                view! {
                    <p class="pc-stars" aria-label=format!("{}/3", g.stars)>{stars(g.stars)}</p>
                    <h3>{t::FINISHED.get(fr)}</h3>
                    <p>{format!("{}/{} {}", g.correct, g.total, t::FIRST_TIME.get(fr))}</p>
                    {review}
                }
            })}
            <div class="actions">
                <button class="button secondary" on:click=move |_| shared.go(Screen::Exercise(index))>{t::AGAIN.get(fr)}</button>
                {move || next_open().then(|| view! {
                    <button class="button" on:click=move |_| shared.go(Screen::Exercise(index + 1))>{t::NEXT_EXERCISE.get(fr)}</button>
                })}
            </div>
        </div>
    }
}
