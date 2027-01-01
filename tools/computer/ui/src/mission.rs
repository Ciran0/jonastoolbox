//! A mission: the instructions next to the simulated computer.

use crate::computer::Computer;
use crate::pages::Shared;
use crate::result::{Finished, now_ms};
use crate::texts as t;
use jt_computer_engine::missions::{Mission, Run};
use jt_computer_engine::{ACTIVITIES, Answers};
use leptos::prelude::*;

/// A mission.
#[component]
pub fn MissionView(
    /// Position of the exercise.
    index: usize,
    /// The mission.
    mission: &'static Mission,
    /// The page's state.
    shared: Shared,
) -> impl IntoView {
    let fr = shared.fr;
    let started = now_ms();
    let run = RwSignal::new(Run::new(mission));
    // Counts the restarts: the computer is rebuilt for each one.
    let round = RwSignal::new(0u32);
    let help = RwSignal::new(None::<usize>);
    let step = Memo::new(move |_| run.with(Run::step));
    let complete = Memo::new(move |_| run.with(Run::complete));
    let help_allowed = shared.settings.with_value(|s| s.show_help);

    let steps = mission
        .steps
        .iter()
        .enumerate()
        .map(|(i, s)| {
            view! {
                <li class:done=move || { step.get() > i } class:current=move || step.get() == i>
                    {s.text.get(fr)}
                    {move || (help_allowed && step.get() == i).then(|| if help.get() == Some(i) {
                        view! { <p class="pc-help">"💡 " {s.help.get(fr)}</p> }.into_any()
                    } else {
                        view! {
                            <button class="link-button small" on:click=move |_| help.set(Some(i))>{t::HOW.get(fr)}</button>
                        }.into_any()
                    })}
                </li>
            }
        })
        .collect_view();
    view! {
        {move || complete.get().then(|| view! {
            <p class="pc-message good" role="status">{t::MISSION_DONE.get(fr)}</p>
            <Finished index seed=0 answers=Answers::Actions(run.with_untracked(|r| r.log().to_vec())) started shared/>
        })}
        <div class="pc-mission-view">
        <div class="pc-mission">
            <p>{mission.story.get(fr)}</p>
            <ol class="pc-steps" aria-label=ACTIVITIES[index].title.get(fr)>{steps}</ol>
            {move || (!complete.get()).then(|| view! {
                <button class="link-button small" on:click=move |_| {
                    run.set(Run::new(mission));
                    help.set(None);
                    round.update(|r| *r += 1);
                }>"↺ " {t::RESTART.get(fr)}</button>
            })}
        </div>
        {move || {
            round.track();
            view! { <Computer run fr/> }
        }}
        </div>
    }
}
