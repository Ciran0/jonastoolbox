//! Small display pieces: lesson text, examples to change, the list of problems, the goals,
//! the stars.

use crate::editor::CodeEditor;
use crate::preview::{Analysis, Preview, analyse, rested};
use crate::texts::Texts;
use jt_css_engine::check::Check;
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

/// An example the student can change, next to its result.
#[component]
pub fn CodeExample(
    /// The example's code.
    code: &'static str,
    /// Interface texts.
    t: &'static Texts,
) -> impl IntoView {
    let start = code;
    let code = RwSignal::new(start.to_string());
    let calm = rested(code);
    let analysis = analyse(calm, false, RwSignal::new(None));
    view! {
        <div class="web-example">
            <div>
                <CodeEditor code wrong=wrong_lines(analysis) label=t.editor_label/>
                {move || (code.with(|c| c != start)).then(|| view! {
                    <button class="link-button" on:click=move |_| code.set(start.to_string())>{t.reset}</button>
                })}
            </div>
            <div class="web-stage"><Preview code=calm drawing=false title=t.result_title/></div>
            <Problems analysis t/>
        </div>
    }
}

/// The lines to mark in the editor.
pub fn wrong_lines(analysis: RwSignal<Analysis>) -> Signal<Vec<usize>> {
    Signal::derive(move || {
        analysis.with(|a| {
            let wrong = a.problems.iter().filter(|p| p.is_error());
            wrong.map(|p| p.line).collect()
        })
    })
}

/// What is wrong in the code, line by line.
#[component]
pub fn Problems(
    /// What the engine said.
    analysis: RwSignal<Analysis>,
    /// Interface texts.
    t: &'static Texts,
) -> impl IntoView {
    let items = move || {
        analysis.with(|a| {
            a.problems
                .iter()
                .map(|p| {
                    view! {
                        <li class:remark=!p.is_error()>
                            <strong>{format!("{} {}", t.line, p.line)}</strong>
                            " · " {rich_text(&p.message(t.fr))}
                        </li>
                    }
                })
                .collect_view()
        })
    };
    view! { <ul class="web-problems" aria-live="polite">{items}</ul> }
}

/// The list of an exercise's checks, coloured once there are outcomes.
pub fn check_list(
    checks: &'static [Check],
    outcomes: Option<&[bool]>,
    t: &'static Texts,
) -> impl IntoView + use<> {
    checks
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let (mark, class) = match outcomes.and_then(|o| o.get(i)) {
                None => ("○", ""),
                Some(true) => ("✓", "web-ok"),
                Some(false) => ("✗", "web-ko"),
            };
            view! { <li class=class><span class="web-mark">{mark}</span> {rich_text(&c.describe(t.fr))}</li> }
        })
        .collect_view()
}

/// Stars won out of three.
pub fn stars(won: u8) -> impl IntoView {
    let text: String = (0..3).map(|i| if i < won { '★' } else { '☆' }).collect();
    view! { <span class="web-stars" role="img" aria-label=format!("{won}/3 ★")>{text}</span> }
}

/// A share as a percentage with one decimal, never rounded up to a perfect score.
pub fn percent(share: f32, fr: bool) -> String {
    let text = format!("{:.1}", (share * 1000.0).floor() / 10.0);
    if fr {
        format!("{} %", text.replace('.', ","))
    } else {
        format!("{text}%")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentages_are_not_rounded_up() {
        assert_eq!(percent(0.9999, true), "99,9 %");
        assert_eq!(percent(1.0, false), "100.0%");
    }
}
