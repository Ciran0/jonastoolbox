//! The student's page: the chapters, a scene to explore, an exercise.
//!
//! Following the resource rule (docs/src/architecture.md), the only resource is created at
//! the top of [`ComputerPage`] and never refetched: after each exercise, the progress is
//! updated in place from the server's answer.

use crate::MANIFEST;
use crate::api::{Overview, my_overview};
use crate::assembly::AssemblyView;
use crate::mission::MissionView;
use crate::progress::StudentProgress;
use crate::quiz::QuizView;
use crate::result::stars;
use crate::scene::{Marks, SceneView, Thumbnail};
use crate::settings::ComputerSettings;
use crate::texts as t;
use jt_computer_engine::parts::part;
use jt_computer_engine::{ACTIVITIES, Chapter, Kind, Scene};
use jt_tool_api::ui::ProgressBar;
use jt_tool_api::{AppError, Lang, use_lang};
use leptos::prelude::*;
use std::collections::BTreeSet;

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// The chapters.
    Home,
    /// The scene of a chapter.
    Explore(Chapter),
    /// The exercise at this position.
    Exercise(usize),
}

/// The state shared by the screens.
#[derive(Clone, Copy)]
pub struct Shared {
    /// What is shown, with a counter: going to the same exercise restarts it.
    screen: RwSignal<(Screen, u32)>,
    /// The settings of the class.
    pub settings: StoredValue<ComputerSettings>,
    /// The student's results.
    pub progress: RwSignal<StudentProgress>,
    /// Parts discovered while exploring, until the page is closed.
    seen: RwSignal<BTreeSet<&'static str>>,
    /// Language.
    pub fr: bool,
}

impl Shared {
    /// Shows a screen.
    pub fn go(&self, screen: Screen) {
        self.screen.update(|s| *s = (screen, s.1 + 1));
        #[cfg(feature = "hydrate")]
        window().scroll_to_with_x_and_y(0.0, 0.0);
    }
}

/// The tool's student page.
#[component]
pub fn ComputerPage() -> impl IntoView {
    let lang = use_lang();
    let fr = lang == Lang::Fr;
    let data = Resource::new(|| (), |()| my_overview());
    view! {
        <div class="tool tool-computer">
            <h1>{MANIFEST.icon} " " {MANIFEST.name.get(lang)}</h1>
            <Transition fallback=move || view! { <p class="muted">{t::LOADING.get(fr)}</p> }>
                {move || Suspend::new(async move { screens(data.await, lang) })}
            </Transition>
        </div>
    }
}

fn screens(data: Result<Overview, AppError>, lang: Lang) -> AnyView {
    let data = match data {
        Ok(d) => d,
        Err(e) => return view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
    };
    let shared = Shared {
        screen: RwSignal::new((Screen::Home, 0)),
        settings: StoredValue::new(data.settings),
        progress: RwSignal::new(data.progress),
        seen: RwSignal::new(BTreeSet::new()),
        fr: lang == Lang::Fr,
    };
    view! {
        {move || match shared.screen.get().0 {
            Screen::Home => view! { <Home shared/> }.into_any(),
            Screen::Explore(chapter) => view! { <Explore chapter shared/> }.into_any(),
            Screen::Exercise(index) => view! { <Exercise index shared/> }.into_any(),
        }}
    }
    .into_any()
}

/// The chapters with their exercises.
#[component]
fn Home(shared: Shared) -> impl IntoView {
    let fr = shared.fr;
    let chapters = Chapter::ALL
        .into_iter()
        .enumerate()
        .map(|(n, c)| {
            let open = shared.settings.with_value(|s| s.chapter_open(c));
            let (won, all) = shared.progress.with_untracked(|p| p.chapter(c));
            let explore = c.scene().map(|scene| {
                view! {
                    <button class="pc-explore" disabled=!open on:click=move |_| shared.go(Screen::Explore(c))>
                        <Thumbnail scene/>
                        <span>"🔍 " {t::EXPLORE.get(fr)}</span>
                    </button>
                }
            });
            let body = if open {
                view! {
                    {c.scene().is_none().then(|| view! { <p class="muted small">{t::MISSIONS_INTRO.get(fr)}</p> })}
                    <Exercises chapter=c shared/>
                }
                .into_any()
            } else {
                view! { <p class="muted">"🔒 " {t::CLOSED.get(fr)}</p> }.into_any()
            };
            view! {
                <section class="card pc-chapter" class:closed=!open class:pc-wide=c.scene().is_none()>
                    <h2 class="card-title">{format!("{}. {}", n + 1, c.title().get(fr))}
                        <span class="pc-count">{format!("{won}/{all} ★")}</span></h2>
                    {explore}
                    {body}
                </section>
            }
        })
        .collect_view();
    view! {
        <p>{t::INTRO.get(fr)}</p>
        <ProgressBar value=shared.progress.with_untracked(StudentProgress::completion)/>
        <div class="pc-chapters">{chapters}</div>
    }
}

/// The exercises of a chapter.
#[component]
fn Exercises(chapter: Chapter, shared: Shared) -> impl IntoView {
    let fr = shared.fr;
    let items = ACTIVITIES
        .iter()
        .enumerate()
        .filter(|(_, a)| a.chapter == chapter)
        .map(|(i, a)| {
            let (open, won) = shared.progress.with_untracked(|p| {
                (
                    shared.settings.with_value(|s| s.activity_open(i, p)),
                    p.stars_in(a.id),
                )
            });
            let mark = if open {
                view! { <span class="pc-stars-small" class:none=won == 0>{stars(won)}</span> }
                    .into_any()
            } else {
                view! { <span title=t::LOCKED.get(fr)>"🔒"</span> }.into_any()
            };
            view! {
                <li><button disabled=!open on:click=move |_| shared.go(Screen::Exercise(i))>
                    <span>{a.title.get(fr)}</span> {mark}
                </button></li>
            }
        })
        .collect_view();
    view! { <ul class="pc-exercises">{items}</ul> }
}

/// A scene to explore freely.
#[component]
fn Explore(chapter: Chapter, shared: Shared) -> impl IntoView {
    let fr = shared.fr;
    view! {
        <nav class="pc-nav"><button class="link-button" on:click=move |_| shared.go(Screen::Home)>"← " {t::BACK.get(fr)}</button></nav>
        <h2>{chapter.title().get(fr)}</h2>
        {chapter.scene().map(|scene| view! { <ExploreScene scene shared/> })}
        <section class="card">
            <h3>{t::EXERCISES.get(fr)}</h3>
            <Exercises chapter shared/>
        </section>
    }
}

#[component]
fn ExploreScene(scene: &'static Scene, shared: Shared) -> impl IntoView {
    let fr = shared.fr;
    let marks = Marks::default();
    let pick = move |id: &'static str| {
        marks.lit.set(Some(id));
        shared.seen.update(|s| {
            s.insert(id);
        });
    };
    let list = scene
        .parts
        .iter()
        .map(|p| {
            view! {
                <button class="pc-chip" class:seen=move || shared.seen.with(|s| s.contains(p.id))
                    class:chosen=move || marks.lit.get() == Some(p.id)
                    on:click=move |_| pick(p.id)>{p.name.get(fr)}</button>
            }
        })
        .collect_view();
    let count = move || {
        shared
            .seen
            .with(|s| scene.parts.iter().filter(|p| s.contains(p.id)).count())
    };
    view! {
        <p class="muted small">{t::EXPLORE_HELP.get(fr)} " " <strong>{move || format!("{}/{}", count(), scene.parts.len())}</strong> " " {t::SEEN.get(fr)}</p>
        <div class="pc-clickable"><SceneView scene marks on_pick=Callback::new(pick) named=true fr/></div>
        <div class="card pc-info" role="status">
            {move || marks.lit.get().and_then(part).map(|p| view! {
                <h3>{p.name.get(fr)}</h3>
                <p>{p.role.get(fr)}</p>
                <p class="pc-tip"><strong>{t::GOOD_TO_KNOW.get(fr)} " : "</strong>{p.tip.get(fr)}</p>
            })}
            {move || marks.lit.get().is_none().then(|| view! { <p class="muted">{t::EXPLORE_HELP.get(fr)}</p> })}
            {move || (count() == scene.parts.len()).then(|| view! { <p class="pc-message good">{t::ALL_SEEN.get(fr)}</p> })}
        </div>
        <div class="pc-chips">{list}</div>
    }
}

/// An exercise.
#[component]
fn Exercise(index: usize, shared: Shared) -> impl IntoView {
    let fr = shared.fr;
    let a = &ACTIVITIES[index];
    let body = match a.kind {
        Kind::Assembly => view! { <AssemblyView index shared/> }.into_any(),
        Kind::Mission(mission) => view! { <MissionView index mission shared/> }.into_any(),
        _ => view! { <QuizView index shared/> }.into_any(),
    };
    view! {
        <nav class="pc-nav"><button class="link-button" on:click=move |_| shared.go(Screen::Home)>"← " {t::BACK.get(fr)}</button></nav>
        <section class="card">
            <h2 class="card-title">{a.chapter.title().get(fr)} " · " {a.title.get(fr)}</h2>
            {body}
        </section>
    }
}
