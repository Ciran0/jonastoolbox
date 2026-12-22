//! The code editor: a transparent `<textarea>` laid over a coloured copy of the code.
//!
//! Both share one grid cell, the same font and the same padding, so the caret lines up
//! with the coloured text; the coloured copy sets the size, so neither scrolls on its own
//! (the frame scrolls both together). Tab inserts a tab instead of leaving the field, and
//! Enter keeps the current indentation, adding one level after a `:` — the two things
//! beginners most often get wrong in GDScript.

use crate::highlight::highlight;
use leptos::prelude::*;

/// A coloured, read-only rendering of `code`, one block per line; `error_line` (from 1)
/// is marked.
pub fn code_lines(code: &str, error_line: Option<usize>) -> impl IntoView + use<> {
    let mut lines: Vec<&str> = code.split('\n').collect();
    if lines.is_empty() {
        lines.push("");
    }
    lines
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            let pieces = highlight(line)
                .into_iter()
                .map(|(tok, text)| view! { <span class=tok.class()>{text}</span> })
                .collect_view();
            // An empty block would collapse: keep its height with a space.
            let filler = line.is_empty().then_some(" ");
            view! { <span class="gd-line" class:gd-error-line=error_line == Some(i + 1)>{pieces}{filler}</span> }
        })
        .collect_view()
}

/// The editor.
#[component]
pub fn CodeEditor(
    /// The code, updated on every key press.
    code: RwSignal<String>,
    /// Line (from 1) to mark as wrong.
    #[prop(into)]
    error_line: Signal<Option<usize>>,
    /// Accessible name of the text field.
    label: &'static str,
) -> impl IntoView {
    let line_count = move || code.with(|c| c.split('\n').count());
    let gutter = move || {
        (1..=line_count())
            .map(|n| view! { <span class:gd-error-line=move || error_line.get() == Some(n)>{n}</span> })
            .collect_view()
    };
    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        let key = ev.key();
        if ev.ctrl_key()
            || ev.alt_key()
            || ev.meta_key()
            || ev.shift_key()
            || (key != "Tab" && key != "Enter")
        {
            return;
        }
        let area = event_target::<web_sys::HtmlTextAreaElement>(&ev);
        let value = area.value();
        let (Ok(Some(start)), Ok(Some(end))) = (area.selection_start(), area.selection_end())
        else {
            return;
        };
        // The browser counts in UTF-16 units; Rust strings in bytes.
        let start = byte_index(&value, start as usize);
        let end = byte_index(&value, end as usize);
        let insert = if key == "Tab" {
            "\t".to_string()
        } else {
            new_line(&value[..start])
        };
        ev.prevent_default();
        let updated = format!("{}{}{}", &value[..start], insert, &value[end..]);
        let caret = utf16_len(&value[..start]) + utf16_len(&insert);
        area.set_value(&updated);
        let caret = u32::try_from(caret).unwrap_or(u32::MAX);
        // Moving the caret cannot fail on a textarea; nothing useful to do if it did.
        let _ = area.set_selection_range(caret, caret);
        code.set(updated);
    };
    view! {
        <div class="gd-editor">
            <div class="gd-gutter" aria-hidden="true">{gutter}</div>
            <div class="gd-code">
                <pre class="gd-highlight" aria-hidden="true">{move || code.with(|c| code_lines(c, error_line.get()))}</pre>
                <textarea class="gd-input" spellcheck="false" autocomplete="off" autocapitalize="off"
                    wrap="off" aria-label=label
                    prop:value=move || code.get()
                    on:input=move |ev| code.set(event_target_value(&ev))
                    on:keydown=on_keydown></textarea>
            </div>
        </div>
    }
}

/// What Enter inserts after `before` (the text up to the caret): a newline, the current
/// line's indentation, and one more tab after a `:`.
pub fn new_line(before: &str) -> String {
    let line = before.rsplit('\n').next().unwrap_or("");
    let indent: String = line
        .chars()
        .take_while(|c| *c == '\t' || *c == ' ')
        .collect();
    let opens_block = line
        .split('#')
        .next()
        .unwrap_or("")
        .trim_end()
        .ends_with(':');
    format!("\n{indent}{}", if opens_block { "\t" } else { "" })
}

/// The byte index of the `units`-th UTF-16 unit of `s` (clamped to its end).
pub fn byte_index(s: &str, units: usize) -> usize {
    let mut count = 0;
    for (i, c) in s.char_indices() {
        if count >= units {
            return i;
        }
        count += c.len_utf16();
    }
    s.len()
}

fn utf16_len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_keeps_and_opens_indentation() {
        assert_eq!(new_line("func _ready():"), "\n\t");
        assert_eq!(new_line("func f():\n\tprint(1)"), "\n\t");
        assert_eq!(new_line("\tif a: # comment"), "\n\t\t");
        assert_eq!(new_line("\tprint(\"a:\") # b"), "\n\t");
        assert_eq!(new_line(""), "\n");
    }

    #[test]
    fn utf16_positions_map_to_bytes() {
        assert_eq!(byte_index("abc", 2), 2);
        assert_eq!(byte_index("éa", 1), 2);
        assert_eq!(byte_index("😀a", 2), 4);
        assert_eq!(byte_index("ab", 10), 2);
    }
}
