//! The student's page: the menu of games with their results, and the player.
//!
//! Following the resource rule (docs/src/architecture.md), the only resource — the
//! student's settings and results — is created at the top of [`MemoryPage`]. The player is
//! rendered outside the `<Transition>`, so reloading the results after a session does not
//! reset it.

use crate::MANIFEST;
use crate::api::{Overview, my_overview};
use crate::player::GamePlayer;
use crate::progress::GameStats;
use crate::texts::{Texts, colon, game_icon, game_name, game_rules, level_label, texts};
use jt_memory_engine::{GameId, MemorySettings};
use jt_tool_api::{AppError, Lang, use_lang};
use leptos::prelude::*;

/// The working-memory trainer's student page.
#[component]
pub fn MemoryPage() -> impl IntoView {
    let lang = use_lang();
    let t = texts(lang);
    let refresh = RwSignal::new(0u32);
    let data = Resource::new(move || refresh.get(), |_| my_overview());
    let playing = RwSignal::new(None::<(GameId, MemorySettings)>);
    let on_exit = Callback::new(move |()| playing.set(None));

    view! {
        <div class="tool tool-memory">
            <h1>{MANIFEST.icon} " " {MANIFEST.name.get(lang)}</h1>
            {move || match playing.get() {
                Some((game, settings)) => view! { <GamePlayer game settings on_exit refresh/> }.into_any(),
                None => view! {
                    <p>{t.intro}</p>
                    <Transition fallback=move || view! { <p class="muted">{t.loading}</p> }>
                        {move || Suspend::new(async move { menu(data.await, playing, t, lang) })}
                    </Transition>
                }
                .into_any(),
            }}
        </div>
    }
}

fn menu(
    data: Result<Overview, AppError>,
    playing: RwSignal<Option<(GameId, MemorySettings)>>,
    t: &'static Texts,
    lang: Lang,
) -> AnyView {
    let data = match data {
        Ok(d) => d,
        Err(e) => return view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
    };
    if data.settings.games.is_empty() {
        return view! { <p class="muted">{t.no_games}</p> }.into_any();
    }
    let tiles = data
        .settings
        .games
        .iter()
        .copied()
        .map(|game| {
            let stats = data.progress.games.get(&game).cloned();
            let settings = data.settings.clone();
            view! {
                <section class="memory-tile card">
                    <div class="memory-tile-head">
                        <span class="memory-icon" aria-hidden="true">{game_icon(game)}</span>
                        <h2>{game_name(game, lang)}</h2>
                    </div>
                    <p class="small">{game_rules(game, lang)}</p>
                    {tile_stats(game, stats, t, lang)}
                    <button class="button" on:click=move |_| playing.set(Some((game, settings.clone())))>
                        {t.play}
                    </button>
                </section>
            }
        })
        .collect_view();
    view! { <div class="memory-menu">{tiles}</div> }.into_any()
}

fn tile_stats(game: GameId, stats: Option<GameStats>, t: &'static Texts, lang: Lang) -> AnyView {
    let Some(s) = stats else {
        return view! { <p class="muted small">{t.not_played}</p> }.into_any();
    };
    view! {
        <p class="small">
            <strong>{format!("{}{} {}", t.best, colon(lang), level_label(game, s.best_level, lang))}</strong>
            {format!(" · {} {}", s.sessions, t.sessions)}
        </p>
        <Sparkline values=s.history.iter().map(|(_, v)| *v).collect() label=t.history/>
    }
    .into_any()
}

/// A small line chart of levels over sessions (nothing below two values).
#[component]
pub fn Sparkline(
    /// The values, oldest first.
    values: Vec<u8>,
    /// Accessible description.
    label: &'static str,
) -> impl IntoView {
    (values.len() >= 2).then(|| {
        let max = f32::from(values.iter().copied().max().unwrap_or(1).max(1));
        let step = 100.0 / (values.len() - 1) as f32;
        let points = values
            .iter()
            .enumerate()
            .map(|(i, v)| format!("{:.1},{:.1}", i as f32 * step, 28.0 - f32::from(*v) / max * 24.0))
            .collect::<Vec<_>>()
            .join(" ");
        view! {
            <svg class="sparkline" viewBox="0 0 100 30" preserveAspectRatio="none" role="img" aria-label=label>
                <polyline points=points fill="none" stroke="currentColor" stroke-width="2" vector-effect="non-scaling-stroke"/>
            </svg>
        }
    })
}
