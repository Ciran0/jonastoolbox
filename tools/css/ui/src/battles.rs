//! The battles: a gallery of drawings, then the one being copied.

use crate::api::submit_battle;
use crate::editor::CodeEditor;
use crate::pages::{Drafts, confirm, draft, now, scroll_to_top};
use crate::preview::{Comparison, PictureCanvas, analyse, model_picture, rested};
use crate::progress::StudentProgress;
use crate::texts::Texts;
use crate::widgets::{Problems, percent, rich_text, stars, wrong_lines};
use jt_css_engine::battles::{BATTLES, Battle, STARTER};
use jt_css_engine::check::{self, Score};
use jt_css_engine::render;
use jt_tool_api::ui::ErrorBox;
use leptos::prelude::*;
use std::sync::Arc;
use std::time::Duration;

/// The gallery, or the battle opened.
#[component]
pub fn Battles(
    /// The student's progress.
    progress: RwSignal<StudentProgress>,
    /// Code not submitted yet.
    drafts: Drafts,
    /// Interface texts.
    t: &'static Texts,
) -> impl IntoView {
    let open = RwSignal::new(None::<&'static Battle>);
    move || match open.get() {
        Some(b) => view! { <BattleView battle=b open progress drafts t/> }.into_any(),
        None => {
            let cards = BATTLES
                .iter()
                .enumerate()
                .map(|(i, b)| view! { <BattleCard index=i battle=b open progress t/> })
                .collect_view();
            view! {
                <p>{t.battles_intro}</p>
                <ul class="web-battles">{cards}</ul>
            }
            .into_any()
        }
    }
}

/// A drawing of the gallery and the stars won.
#[component]
fn BattleCard(
    index: usize,
    battle: &'static Battle,
    open: RwSignal<Option<&'static Battle>>,
    progress: RwSignal<StudentProgress>,
    t: &'static Texts,
) -> impl IntoView {
    let picture = RwSignal::new(None);
    // One after the other, so that the page answers at once.
    Effect::new(move |_| {
        let wait = Duration::from_millis(20 * index as u64);
        set_timeout(
            move || {
                let drawn = render::read(battle.model).draw().map(Arc::new);
                drop(picture.try_set(drawn));
            },
            wait,
        );
    });
    let best = progress.with(|p| p.battles.get(battle.id).map(|b| b.best));
    let click = move |_| {
        open.set(Some(battle));
        scroll_to_top();
    };
    view! {
        <li>
            <button type="button" class="web-battle" on:click=click>
                <PictureCanvas picture label=battle.title.get(t.fr).to_string()/>
                <strong>{format!("{}. {}", index + 1, battle.title.get(t.fr))}</strong>
                <span class="web-battle-foot">
                    <span class="muted small">{format!("{} {}", t.level, battle.level)}</span>
                    {stars(best.map_or(0, |b| b.stars))}
                </span>
            </button>
        </li>
    }
}

/// One battle.
#[component]
fn BattleView(
    battle: &'static Battle,
    open: RwSignal<Option<&'static Battle>>,
    progress: RwSignal<StudentProgress>,
    drafts: Drafts,
    t: &'static Texts,
) -> impl IntoView {
    let b = battle;
    let submitted = progress.with_untracked(|p| p.battles.get(b.id).map(|s| s.last_code.clone()));
    let code = draft(drafts, b.id, submitted, STARTER);
    let calm = rested(code);
    let model = model_picture(b.model);
    let analysis = analyse(calm, true, model);
    let verdict = RwSignal::new(None::<Score>);
    let error = RwSignal::new(None::<String>);
    let hint = RwSignal::new(false);
    let submit = Action::new(move |code: &String| {
        let code = code.clone();
        async move {
            match submit_battle(b.id.to_string(), code.clone()).await {
                Ok(s) => {
                    progress.update(|p| p.add_battle(b.id, s, code, now()));
                    verdict.set(Some(s));
                    error.set(None);
                }
                Err(e) => error.set(Some(e.message(t.lang()))),
            }
        }
    });
    let reset = move |_| {
        if confirm(t.reset_confirm) {
            code.set(STARTER.to_string());
        }
    };
    let colors = b
        .colors
        .iter()
        .map(|c| {
            view! { <li><span class="web-swatch" style:background=*c></span><code>{*c}</code></li> }
        })
        .collect_view();
    let live = move || {
        analysis.with(|a| {
            let similarity = a.similarity.unwrap_or(0.0);
            let now = check::stars(similarity, a.chars, b.par());
            view! {
                <span>{t.similarity} <strong>{percent(similarity, t.fr)}</strong></span>
                <span><strong>{a.chars}</strong> " " {t.chars}</span>
                {stars(now)}
            }
        })
    };
    let best = move || {
        let best = progress.with(|p| p.battles.get(b.id).map(|s| s.best))?;
        Some(view! {
            <span class="muted">
                {format!("{} {} · {} {} ", t.best, percent(best.similarity, t.fr), best.chars, t.chars)}
                {stars(best.stars)}
            </span>
        })
    };
    let outcome = move || {
        verdict.get().map(|s| {
            let text = match s.stars {
                0 => t.battle_0,
                1 => t.battle_1,
                2 => t.battle_2,
                _ => t.battle_3,
            };
            let class = if s.stars == 0 {
                "warning"
            } else {
                "web-success"
            };
            view! { <p class=class role="status">{text}</p> }
        })
    };
    view! {
        <nav>
            <button class="link-button" on:click=move |_| open.set(None)>{t.battles_back}</button>
        </nav>
        <section class="card web-exercise">
            <h2>{b.title.get(t.fr)}</h2>
            <div class="web-work">
                <div>
                    <CodeEditor code wrong=wrong_lines(analysis) label=t.editor_label/>
                    <p class="muted small">{t.editor_help}</p>
                    <Problems analysis t/>
                    <div class="web-live">{live}</div>
                    <ul class="web-goals small muted">
                        <li>"★ " {t.goal_1}</li>
                        <li>"★★ " {t.goal_2}</li>
                        <li>"★★★ " {t.goal_3.replace("{}", &b.par().to_string())}</li>
                    </ul>
                    {outcome}
                    <div class="actions">
                        <button class="button" disabled=move || submit.pending().get()
                            on:click=move |_| { submit.dispatch(code.get_untracked()); }>
                            {move || if submit.pending().get() { t.checking } else { t.check }}
                        </button>
                        <button class="link-button" on:click=reset>{t.reset}</button>
                        {move || (!hint.get()).then(|| view! {
                            <button class="link-button" on:click=move |_| hint.set(true)>{"💡 "}{t.hint}</button>
                        })}
                        {best}
                    </div>
                    <ErrorBox message=error/>
                    {move || hint.get().then(|| view! { <p class="web-tip">"💡 " {rich_text(b.hint.get(t.fr))}</p> })}
                </div>
                <div>
                    <Comparison code=calm model t/>
                    <h4>{t.colors}</h4>
                    <ul class="web-colors">{colors}</ul>
                </div>
            </div>
        </section>
    }
}
