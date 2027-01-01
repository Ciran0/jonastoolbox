//! Building a PC: components from the tray go to their places in the case.

use crate::art::scene_art;
use crate::pages::Shared;
use crate::result::{Finished, now_ms};
use crate::scene::{PartIcon, view_box};
use crate::texts as t;
use jt_computer_engine::Answers;
use jt_computer_engine::assembly::{Assembly, COMPONENTS, Outcome, SLOTS, component_name};
use jt_computer_engine::rng::SplitMix64;
use leptos::prelude::*;

/// Parts of the drawing that come with the motherboard.
const ON_BOARD: [&str; 3] = ["sata", "battery", "pcie"];
/// Places that are in the case itself; the others appear with the motherboard.
const IN_CASE: [&str; 3] = ["motherboard", "psu", "hdd"];
/// From where the cooler is drawn in the scene to the top of the processor.
const COOLER_ON_CPU: &str = "translate(-310 38)";

/// The PC to build.
#[component]
pub fn AssemblyView(
    /// Position of the exercise.
    index: usize,
    /// The page's state.
    shared: Shared,
) -> impl IntoView {
    let fr = shared.fr;
    let started = now_ms();
    let pc = RwSignal::new(Assembly::default());
    let moves = StoredValue::new(Vec::<(String, String)>::new());
    let chosen = RwSignal::new(None::<&'static str>);
    let message = RwSignal::new(None::<(bool, String)>);
    let mut tray: Vec<&'static str> = COMPONENTS.iter().map(|c| c.id).collect();
    SplitMix64::new(crate::result::new_seed()).shuffle(&mut tray);

    let place = move |slot: &'static str| {
        let Some(id) = chosen.get_untracked() else {
            message.set(Some((false, t::BUILD_CHOOSE.get(fr).to_string())));
            return;
        };
        let name = |id: &str| component_name(id).map_or("", |n| n.get(fr));
        let outcome = pc.try_update(|p| p.place(id, slot));
        if outcome != Some(Outcome::Ignored) {
            moves.update_value(|m| m.push((id.to_string(), slot.to_string())));
        }
        message.set(match outcome {
            Some(Outcome::Installed) => {
                chosen.set(None);
                Some((true, format!("{} : {}", name(id), t::BUILD_OK.get(fr))))
            }
            Some(Outcome::WrongSlot) => {
                Some((false, format!("{} {}", name(id), t::BUILD_WRONG.get(fr))))
            }
            Some(Outcome::Needs(other)) => Some((
                false,
                format!("{} : {}.", t::BUILD_NEEDS.get(fr), name(other)),
            )),
            _ => None,
        });
    };
    let complete = Memo::new(move |_| pc.with(Assembly::complete));

    let tray_items = tray
        .into_iter()
        .map(|id| {
            view! {
                <button class="pc-component" draggable="true"
                    class:chosen=move || chosen.get() == Some(id)
                    class:installed=move || pc.with(|p| p.has(id))
                    disabled=move || pc.with(|p| p.has(id))
                    aria-pressed=move || (chosen.get() == Some(id)).to_string()
                    on:click=move |_| chosen.set(Some(id))
                    on:dragstart=move |_| chosen.set(Some(id))>
                    <PartIcon scene="inside" id/>
                    <span>{component_name(id).map(|n| n.get(fr))}</span>
                </button>
            }
        })
        .collect_view();

    let board = scene_art("inside").map(|art| {
        let drawn = art
            .parts
            .iter()
            .map(|p| {
                let id = p.id;
                let visible = move || {
                    pc.with(|pc| match id {
                        "case" | "fan" => true,
                        _ if ON_BOARD.contains(&id) => pc.has("motherboard"),
                        _ => pc.has(id),
                    })
                };
                let transform = (id == "cooler").then_some(COOLER_ON_CPU);
                view! {
                    <g class="pc-installed" class:hidden=move || !visible() transform=transform inner_html=p.svg></g>
                }
            })
            .collect_view();
        // The drawing order puts the processor over the cooler: draw the cooler again last.
        let slots = SLOTS
            .into_iter()
            .enumerate()
            .filter_map(|(i, slot)| {
                let (x, y, w, h) = art.part(slot)?.area;
                let open = move || {
                    pc.with(|p| {
                        let there = IN_CASE.contains(&slot) || p.has("motherboard");
                        let full = p.has(slot) && (slot != "cpu" || p.has("cooler"));
                        there && !full
                    })
                };
                Some(view! {
                    <g class="pc-slot" class:hidden=move || !open() role="button"
                        tabindex=move || if open() { "0" } else { "-1" }
                        aria-label=format!("{} {}", t::SLOT.get(fr), i + 1)
                        on:click=move |_| place(slot)
                        on:keydown=move |ev| if ev.key() == "Enter" || ev.key() == " " {
                            ev.prevent_default();
                            place(slot);
                        }
                        on:dragover=move |ev| ev.prevent_default()
                        on:drop=move |ev| { ev.prevent_default(); place(slot); }>
                        <rect x=x y=y width=w height=h rx="8"/>
                    </g>
                })
            })
            .collect_view();
        view! {
            <svg class="pc-scene" class:pc-running=move || complete.get() viewBox=view_box(art) role="group">
                <g inner_html=art.back></g>
                {drawn}
                {slots}
            </svg>
        }
    });

    view! {
        <p>{t::BUILD_HELP.get(fr)}</p>
        <p class="pc-message" role="status"
            class:good=move || message.with(|m| m.as_ref().is_some_and(|m| m.0))
            class:bad=move || message.with(|m| m.as_ref().is_some_and(|m| !m.0))>
            {move || if complete.get() {
                t::BUILD_DONE.get(fr).to_string()
            } else {
                message.get().map(|m| m.1).unwrap_or_default()
            }}
        </p>
        {move || complete.get().then(|| view! {
            <Finished index seed=0 answers=Answers::Moves(moves.get_value()) started shared/>
        })}
        <div class="pc-build">
            <div class="pc-tray" class:hidden=move || complete.get()>
                <h3>{t::BUILD_TRAY.get(fr)}</h3>
                {tray_items}
            </div>
            {board}
        </div>
    }
}
