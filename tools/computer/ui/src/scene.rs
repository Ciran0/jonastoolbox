//! The clickable drawings.

use crate::art::{SceneArt, scene_art};
use crate::texts as t;
use jt_computer_engine::{Scene, parts::part};
use leptos::prelude::*;

/// The marks on a scene.
#[derive(Clone, Copy, Default)]
pub struct Marks {
    /// The part in question, or selected.
    pub lit: RwSignal<Option<&'static str>>,
    /// The right answer.
    pub good: RwSignal<Option<&'static str>>,
    /// A wrong answer.
    pub bad: RwSignal<Option<&'static str>>,
}

impl Marks {
    /// Removes every mark.
    pub fn clear(&self) {
        self.lit.set(None);
        self.good.set(None);
        self.bad.set(None);
    }
}

/// `viewBox` of a whole scene.
pub fn view_box(art: &SceneArt) -> String {
    format!("0 0 {} {}", art.size.0, art.size.1)
}

/// A scene whose parts can be clicked (or reached with Tab and chosen with Enter).
#[component]
pub fn SceneView(
    /// The scene.
    scene: &'static Scene,
    /// The marks.
    marks: Marks,
    /// Called with the id of the part clicked.
    on_pick: Callback<&'static str>,
    /// Whether the names may be told (tooltips, screen readers): not during an exercise.
    named: bool,
    /// Language.
    fr: bool,
) -> impl IntoView {
    let art = scene_art(scene.id);
    art.map(|art| {
        let parts = art
            .parts
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let id = p.id;
                let (x, y, w, h) = p.area;
                let label = if named {
                    part(id).map_or("", |p| p.name.get(fr)).to_string()
                } else {
                    format!("{} {}", t::ELEMENT.get(fr), i + 1)
                };
                view! {
                    <g class="pc-part" tabindex="0" role="button" aria-label=label.clone()
                        class:lit=move || marks.lit.get() == Some(id)
                        class:good=move || marks.good.get() == Some(id)
                        class:bad=move || marks.bad.get() == Some(id)
                        on:click=move |_| on_pick.run(id)
                        on:keydown=move |ev| if ev.key() == "Enter" || ev.key() == " " {
                            ev.prevent_default();
                            on_pick.run(id);
                        }>
                        {named.then(|| view! { <title>{label.clone()}</title> })}
                        <g inner_html=p.svg></g>
                        <rect class="pc-hit" x=x y=y width=w height=h rx="8"/>
                    </g>
                }
            })
            .collect_view();
        view! {
            <svg class="pc-scene" viewBox=view_box(art) role="group" aria-label=scene.title.get(fr)>
                <g inner_html=art.back></g>
                {parts}
            </svg>
        }
    })
}

/// A small, lifeless copy of a scene.
#[component]
pub fn Thumbnail(
    /// The scene.
    scene: &'static Scene,
) -> impl IntoView {
    scene_art(scene.id).map(|art| {
        let all: String = std::iter::once(art.back)
            .chain(art.parts.iter().map(|p| p.svg))
            .collect();
        view! {
            <svg class="pc-thumbnail" viewBox=view_box(art) aria-hidden="true">
                <g inner_html=all></g>
            </svg>
        }
    })
}

/// One part alone.
#[component]
pub fn PartIcon(
    /// The scene it is in.
    scene: &'static str,
    /// Its id.
    id: &'static str,
) -> impl IntoView {
    scene_art(scene).and_then(|a| a.part(id)).map(|p| {
        let (x, y, w, h) = p.area;
        view! {
            <svg class="pc-part-icon" viewBox=format!("{x} {y} {w} {h}") aria-hidden="true">
                <g inner_html=p.svg></g>
            </svg>
        }
    })
}
