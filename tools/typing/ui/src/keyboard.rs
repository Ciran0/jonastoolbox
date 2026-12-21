//! The on-screen keyboard: shows where the next key is and which finger presses it, or —
//! for the teacher — which keys a student misses most (a heat map).

use jt_typing_engine::{BELGIAN_AZERTY, Finger, KeyDef, KeyKind};
use leptos::prelude::*;
use std::collections::BTreeMap;

/// CSS class of a finger's colour.
pub fn finger_class(finger: Finger) -> &'static str {
    match finger {
        Finger::LeftPinky | Finger::RightPinky => "kb-f-pinky",
        Finger::LeftRing | Finger::RightRing => "kb-f-ring",
        Finger::LeftMiddle | Finger::RightMiddle => "kb-f-middle",
        Finger::LeftIndex | Finger::RightIndex => "kb-f-index",
        Finger::Thumb => "kb-f-thumb",
    }
}

/// Main label and corner label of a key, e.g. `("A", "")` or `("é", "2")`.
fn labels(key: &KeyDef) -> (String, String) {
    match key.kind {
        KeyKind::Char if key.base.is_alphabetic() && key.base.to_uppercase().eq([key.shift]) => {
            (key.shift.to_string(), String::new())
        }
        KeyKind::Char => (key.base.to_string(), key.shift.to_string()),
        KeyKind::ShiftLeft | KeyKind::ShiftRight => ("⇧".into(), String::new()),
        KeyKind::Space => (String::new(), String::new()),
        KeyKind::AltGr => ("AltGr".into(), String::new()),
        KeyKind::Other(label) => (label.into(), String::new()),
    }
}

/// A Belgian AZERTY keyboard.
#[component]
pub fn Keyboard(
    /// Indexes (in the layout) of the keys to highlight.
    #[prop(into)]
    highlight: Signal<Vec<usize>>,
    /// Optional heat between 0.0 and 1.0 per key index (teacher's view of mistakes).
    #[prop(optional)]
    heat: Option<BTreeMap<usize, f32>>,
) -> impl IntoView {
    let rows = (0..=4u8)
        .map(|row| {
            let keys = BELGIAN_AZERTY
                .keys
                .iter()
                .enumerate()
                .filter(|(_, k)| k.row == row)
                .map(|(i, key)| {
                    let (main, corner) = labels(key);
                    let bump = matches!(key.base, 'f' | 'j');
                    let class = format!(
                        "kb-key {}{}",
                        finger_class(key.finger),
                        if bump { " kb-bump" } else { "" }
                    );
                    let style = match heat.as_ref().and_then(|h| h.get(&i)) {
                        Some(h) => format!("flex-grow:{};background:rgba(220,38,38,{:.2})", key.width, 0.15 + 0.85 * h),
                        None => format!("flex-grow:{}", key.width),
                    };
                    view! {
                        <div class=class style=style class:kb-next=move || highlight.with(|h| h.contains(&i))>
                            <span class="kb-corner">{corner}</span>
                            <span class="kb-main">{main}</span>
                        </div>
                    }
                })
                .collect_view();
            view! { <div class="kb-row">{keys}</div> }
        })
        .collect_view();
    view! { <div class="keyboard" aria-hidden="true">{rows}</div> }
}
