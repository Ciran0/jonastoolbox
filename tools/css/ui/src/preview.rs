//! The student's page as the browser shows it, the model, and the comparison of the two.
//!
//! The page is shown in a sandboxed `<iframe>`: no scripts, no forms, no links that open,
//! nothing loaded from elsewhere. That matters as much for the teacher, who looks at
//! students' code, as for the student.

use crate::texts::Texts;
use jt_css_engine::problem::{Kind, Problem};
use jt_css_engine::render::{self, Picture};
use jt_css_engine::{check, style};
use leptos::html::Canvas;
use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;
use std::sync::Arc;
use std::time::Duration;

/// How long the code must rest before it is drawn again.
const REST: Duration = Duration::from_millis(250);

/// What is put before the student's code: nothing may be loaded or run, and links would
/// open in a new tab, which the sandbox refuses.
const HEAD: &str = "<!doctype html><meta http-equiv=\"Content-Security-Policy\" \
    content=\"default-src 'none'; style-src 'unsafe-inline'\"><base target=\"_blank\">";

/// The code once the student stops typing for an instant.
pub fn rested(code: RwSignal<String>) -> RwSignal<String> {
    let out = RwSignal::new(code.get_untracked());
    let waiting = StoredValue::new(None::<TimeoutHandle>);
    Effect::new(move |before: Option<()>| {
        let now = code.get();
        if before.is_none() {
            return;
        }
        if let Some(h) = waiting.get_value() {
            h.clear();
        }
        // `try_set`: the page may be gone when the time comes.
        let later = move || drop(out.try_set(now));
        waiting.set_value(set_timeout_with_handle(later, REST).ok());
    });
    out
}

/// A student's page, shown by the browser.
#[component]
pub fn Preview(
    /// The code to show.
    #[prop(into)]
    code: Signal<String>,
    /// For drawings: always 400 × 300 pixels, without scroll bars.
    drawing: bool,
    /// Accessible name.
    title: &'static str,
) -> impl IntoView {
    // Scroll bars would take room from the drawing.
    let scrolling =
        leptos::attr::custom::custom_attribute("scrolling", if drawing { "no" } else { "auto" });
    view! {
        <iframe class="web-frame" class:drawing=drawing sandbox="" title=title
            srcdoc=move || code.with(|c| format!("{HEAD}{c}"))
            {..scrolling}></iframe>
    }
}

/// What the engine says of some code, in the browser.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Analysis {
    /// Mistakes and remarks.
    pub problems: Vec<Problem>,
    /// How close the drawing is to the model, if there is one.
    pub similarity: Option<f32>,
    /// Characters of code, spaces aside.
    pub chars: u32,
}

/// The drawing of a model. Computed in the browser only.
pub fn model_picture(model: &'static str) -> RwSignal<Option<Arc<Picture>>> {
    let out = RwSignal::new(None);
    Effect::new(move |_| out.set(render::read(model).draw().map(Arc::new)));
    out
}

/// Reads (and draws, if there is a model) the code each time it rests. In the browser
/// only: the page is first shown without.
pub fn analyse(
    code: RwSignal<String>,
    drawing: bool,
    model: RwSignal<Option<Arc<Picture>>>,
) -> RwSignal<Analysis> {
    let out = RwSignal::new(Analysis::default());
    Effect::new(move |_| {
        let source = code.get();
        let d = render::read(&source);
        let mut problems = d.problems(&source, drawing);
        let similarity = model.get().map(|m| match d.draw() {
            Some(picture) => render::similarity(&picture, &m),
            None => {
                let kind = Kind::TooHeavy;
                problems.push(Problem { line: 1, kind });
                0.0
            }
        });
        out.set(Analysis {
            problems,
            similarity,
            chars: check::count_chars(&source),
        });
    });
    out
}

/// A drawing of the engine, in a canvas.
#[component]
pub fn PictureCanvas(
    /// The drawing; nothing is shown until it is there.
    picture: RwSignal<Option<Arc<Picture>>>,
    /// Accessible name.
    label: String,
) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    Effect::new(move |_| {
        if let (Some(c), Some(p)) = (canvas.get(), picture.get()) {
            // A browser without canvas shows an empty frame; the rest still works.
            let _ = paint(&c, &p);
        }
    });
    view! {
        <canvas node_ref=canvas class="web-canvas" role="img" aria-label=label
            width=style::WIDTH.to_string() height=style::HEIGHT.to_string()></canvas>
    }
}

fn paint(canvas: &web_sys::HtmlCanvasElement, picture: &Picture) -> Option<()> {
    use web_sys::wasm_bindgen::{Clamped, JsCast};
    let context = canvas
        .get_context("2d")
        .ok()??
        .dyn_into::<web_sys::CanvasRenderingContext2d>()
        .ok()?;
    let bytes: Vec<u8> = picture
        .iter()
        .flat_map(|[r, g, b]| [*r, *g, *b, 255])
        .collect();
    let (w, h) = (style::WIDTH as u32, style::HEIGHT as u32);
    let image = web_sys::ImageData::new_with_u8_clamped_array_and_sh(Clamped(&bytes), w, h).ok()?;
    context.put_image_data(&image, 0.0, 0.0).ok()
}

/// How the student's drawing and the model are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Normal,
    Slide,
    Diff,
}

/// The student's drawing next to the model, with two ways to compare them.
#[component]
pub fn Comparison(
    /// The student's code, at rest.
    code: RwSignal<String>,
    /// The model.
    model: RwSignal<Option<Arc<Picture>>>,
    /// Interface texts.
    t: &'static Texts,
) -> impl IntoView {
    let mode = RwSignal::new(Mode::Normal);
    let share = RwSignal::new(50u32);
    let button = move |m: Mode, label: &'static str| {
        view! {
            <button type="button" aria-pressed=move || (mode.get() == m).to_string()
                on:click=move |_| mode.set(m)>{label}</button>
        }
    };
    // The model, over the student's drawing.
    let cut = move || match mode.get() {
        Mode::Slide => format!("inset(0 0 0 {}%)", 100 - share.get()),
        _ => "none".to_string(),
    };
    let position = RwSignal::new(None::<(i32, i32)>);
    let on_move = move |ev: leptos::ev::MouseEvent| {
        let canvas = event_target::<web_sys::HtmlCanvasElement>(&ev);
        // The model is smaller than 400 pixels on a narrow screen.
        let scale = style::WIDTH / (canvas.offset_width().max(1) as f32);
        let real = |v: i32, max: f32| (v as f32 * scale).round().clamp(0.0, max) as i32;
        position.set(Some((
            real(ev.offset_x(), style::WIDTH),
            real(ev.offset_y(), style::HEIGHT),
        )));
    };
    view! {
        <div class="web-views">
            <figure>
                <figcaption>
                    {t.result}
                    <span class="web-modes">
                        {button(Mode::Normal, t.view_normal)}
                        {button(Mode::Slide, t.view_slide)}
                        {button(Mode::Diff, t.view_diff)}
                    </span>
                </figcaption>
                <div class="web-stage" class:diff=move || mode.get() == Mode::Diff>
                    <Preview code drawing=true title=t.result_title/>
                    <div class="web-over" hidden=move || mode.get() == Mode::Normal style:clip-path=cut>
                        <PictureCanvas picture=model label=t.model.to_string()/>
                    </div>
                </div>
                {move || (mode.get() == Mode::Slide).then(|| view! {
                    <input type="range" min="0" max="100" class="web-slide" aria-label=t.slide_label
                        prop:value=share.get_untracked().to_string()
                        on:input=move |ev| {
                            if let Ok(v) = event_target_value(&ev).parse::<u32>() { share.set(v.min(100)); }
                        }/>
                })}
                {move || (mode.get() == Mode::Diff).then(|| view! { <p class="muted small">{t.diff_help}</p> })}
            </figure>
            <figure>
                <figcaption>
                    {t.model}
                    <span class="web-position">{move || position.get().map(|(x, y)| format!("x {x} · y {y}"))}</span>
                </figcaption>
                <div class="web-stage" on:mousemove=on_move on:mouseleave=move |_| position.set(None)>
                    <PictureCanvas picture=model label=t.model.to_string()/>
                </div>
                <p class="muted small web-mouse">{t.model_help}</p>
            </figure>
        </div>
    }
}
