//! Display pieces shared by the student and teacher pages: lesson text, runnable examples,
//! the console, the list of checks and the turtle's drawing.

use crate::editor::code_lines;
use crate::texts::Texts;
use jt_gdscript_engine::checks::CheckOutcome;
use jt_gdscript_engine::turtle::Drawing;
use jt_gdscript_engine::{Check, Report, run_program};
use leptos::prelude::*;

/// Lesson text with `code` and **bold** marks.
pub fn rich_text(text: &str) -> impl IntoView + use<> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let next_code = rest.find('`');
        let next_bold = rest.find("**");
        let (at, is_code) = match (next_code, next_bold) {
            (Some(c), Some(b)) if b < c => (b, false),
            (Some(c), _) => (c, true),
            (None, Some(b)) => (b, false),
            (None, None) => {
                pieces.push(view! { {rest.to_string()} }.into_any());
                break;
            }
        };
        let mark = if is_code { "`" } else { "**" };
        let after = &rest[at + mark.len()..];
        let Some(close) = after.find(mark) else {
            pieces.push(view! { {rest.to_string()} }.into_any());
            break;
        };
        pieces.push(view! { {rest[..at].to_string()} }.into_any());
        let inner = after[..close].to_string();
        pieces.push(if is_code {
            view! { <code>{inner}</code> }.into_any()
        } else {
            view! { <strong>{inner}</strong> }.into_any()
        });
        rest = &after[close + mark.len()..];
    }
    pieces.collect_view()
}

/// A lesson's code example, with a Run button that runs it in the browser.
#[component]
pub fn CodeExample(
    /// The example's code.
    code: &'static str,
    /// Interface texts.
    t: &'static Texts,
) -> impl IntoView {
    let report = RwSignal::new(None::<Report>);
    view! {
        <div class="gd-example">
            <pre class="gd-highlight gd-static">{code_lines(code, None)}</pre>
            <div class="actions">
                <button class="button secondary small-button" on:click=move |_| report.set(Some(run_program(code)))>{t.run}</button>
            </div>
            {move || report.get().map(|r| view! { <RunOutput report=r t ghost=None/> })}
        </div>
    }
}

/// The console, the error and the drawing of a run.
#[component]
pub fn RunOutput(
    /// What the run gave.
    report: Report,
    /// Interface texts.
    t: &'static Texts,
    /// The model drawing to show underneath, for turtle exercises.
    ghost: Option<Drawing>,
) -> impl IntoView {
    let lang_fr = t.fr;
    // A drawing-only program needs no empty console.
    let has_drawing = report.drawing.is_some() || ghost.is_some();
    let console = (!report.output.is_empty() || !has_drawing).then(|| {
        if report.output.is_empty() {
            view! { <span class="muted">{t.no_output}</span> }.into_any()
        } else {
            report
                .output
                .iter()
                .map(|l| view! { <span class="gd-out-line">{l.clone()}</span> })
                .collect_view()
                .into_any()
        }
    });
    let error = report
        .error
        .as_ref()
        .map(|e| view! { <p class="error-box gd-error" role="alert">{e.message(lang_fr)}</p> });
    let drawing = has_drawing.then(|| view! { <TurtleCanvas drawing=report.drawing.clone().unwrap_or_default() ghost label=t.drawing/> });
    view! {
        <div class="gd-output">
            {error}
            {console.map(|lines| view! { <div class="gd-console" aria-label=t.console>{lines}</div> })}
            {drawing}
        </div>
    }
}

/// The list of an exercise's checks, coloured once the exercise has been checked.
pub fn check_list(
    checks: &'static [Check],
    outcomes: Option<&[CheckOutcome]>,
    t: &'static Texts,
) -> impl IntoView + use<> {
    let fr = t.fr;
    checks
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let outcome = outcomes.and_then(|o| o.get(i)).cloned();
            let (mark, class) = match &outcome {
                None => ("○", "gd-check"),
                Some(o) if o.passed => ("✓", "gd-check gd-check-ok"),
                Some(_) => ("✗", "gd-check gd-check-ko"),
            };
            let got = outcome
                .filter(|o| !o.passed)
                .and_then(|o| o.got)
                .map(|g| view! { <span class="muted">{format!(" ({} : {g})", t.got)}</span> });
            view! { <li class=class><span class="gd-check-mark">{mark}</span> {rich_text(&c.describe(fr))} {got}</li> }
        })
        .collect_view()
}

/// The turtle's drawing as an SVG, with an optional model drawn faintly underneath.
#[component]
pub fn TurtleCanvas(
    /// The student's drawing.
    drawing: Drawing,
    /// The model, if any.
    ghost: Option<Drawing>,
    /// Accessible description.
    label: &'static str,
) -> impl IntoView {
    let mut b = drawing.bounds();
    if let Some(g) = &ghost {
        let gb = g.bounds();
        b = (b.0.min(gb.0), b.1.min(gb.1), b.2.max(gb.2), b.3.max(gb.3));
    }
    let pad = 20.0;
    let (w, h) = (
        (b.2 - b.0).max(100.0) + 2.0 * pad,
        (b.3 - b.1).max(60.0) + 2.0 * pad,
    );
    let view_box = format!("{:.1} {:.1} {w:.1} {h:.1}", b.0 - pad, b.1 - pad);
    let lines = |d: &Drawing, class: &'static str| {
        d.segments
            .iter()
            .map(|(x1, y1, x2, y2)| {
                view! {
                    <line class=class x1=format!("{x1:.1}") y1=format!("{y1:.1}") x2=format!("{x2:.1}") y2=format!("{y2:.1}")
                        vector-effect="non-scaling-stroke"/>
                }
            })
            .collect_view()
    };
    let ghost_lines = ghost.as_ref().map(|g| lines(g, "gd-ghost"));
    let own = lines(&drawing, "gd-stroke");
    let turtle = format!(
        "translate({:.1} {:.1}) rotate({:.1})",
        drawing.x, drawing.y, drawing.angle
    );
    view! {
        <svg class="gd-turtle" viewBox=view_box role="img" aria-label=label style:max-height=format!("{}px", h.min(360.0))>
            {ghost_lines}
            {own}
            <polygon class="gd-turtle-head" points="9,0 -6,-6 -3,0 -6,6" transform=turtle/>
        </svg>
    }
}
