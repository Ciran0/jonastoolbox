//! The code editor: a transparent `<textarea>` laid over a coloured copy of the code.
//!
//! Both share one grid cell, the same font and the same padding, so the caret lines up
//! with the coloured text; the coloured copy sets the size, so neither scrolls on its own
//! (the frame scrolls both together). Tab inserts two spaces instead of leaving the field
//! (Escape, then Tab, leaves it), and Enter keeps the current indentation, adding one
//! level after a `{` or an opening tag.

use crate::highlight::highlight;
use leptos::prelude::*;

/// A coloured, read-only rendering of `code`, one block per line; the lines in `wrong`
/// (from 1) are marked.
pub fn code_lines(code: &str, wrong: &[usize]) -> impl IntoView + use<> {
    highlight(code)
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            // An empty block would collapse: keep its height with a space.
            let filler = line.is_empty().then_some(" ");
            let pieces = line
                .into_iter()
                .map(|(tok, text)| view! { <span class=tok.class()>{text}</span> })
                .collect_view();
            view! { <span class="web-line" class:web-error-line=wrong.contains(&(i + 1))>{pieces}{filler}</span> }
        })
        .collect_view()
}

/// The editor.
#[component]
pub fn CodeEditor(
    /// The code, updated on every key press.
    code: RwSignal<String>,
    /// Lines (from 1) to mark as wrong.
    #[prop(into)]
    wrong: Signal<Vec<usize>>,
    /// Accessible name of the text field.
    label: &'static str,
) -> impl IntoView {
    let line_count = move || code.with(|c| c.split('\n').count());
    let gutter = move || {
        (1..=line_count())
            .map(|n| view! { <span class:web-error-line=move || wrong.with(|w| w.contains(&n))>{n}</span> })
            .collect_view()
    };
    let leaving = StoredValue::new(false);
    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        let key = ev.key();
        // After Escape, Tab moves to the next control, for those who use only the keyboard.
        leaving.set_value(key == "Escape" || (key == "Tab" && leaving.get_value()));
        if ev.ctrl_key()
            || ev.alt_key()
            || ev.meta_key()
            || ev.shift_key()
            || (key != "Tab" && key != "Enter")
            || leaving.get_value()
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
            INDENT.to_string()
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
        <div class="web-editor">
            <div class="web-gutter" aria-hidden="true">{gutter}</div>
            <div class="web-code">
                <pre class="web-highlight" aria-hidden="true">{move || code.with(|c| wrong.with(|w| code_lines(c, w)))}</pre>
                <textarea class="web-input" spellcheck="false" autocomplete="off" autocapitalize="off"
                    wrap="off" aria-label=label
                    prop:value=move || code.get()
                    on:input=move |ev| code.set(event_target_value(&ev))
                    on:keydown=on_keydown></textarea>
            </div>
        </div>
    }
}

/// One level of indentation.
const INDENT: &str = "  ";

/// What Enter inserts after `before` (the text up to the caret): a new line, the current
/// line's indentation, and one more level after a `{` or an opening tag.
pub fn new_line(before: &str) -> String {
    let line = before.rsplit('\n').next().unwrap_or("");
    let indent: String = line
        .chars()
        .take_while(|c| *c == '\t' || *c == ' ')
        .collect();
    let line = line.trim();
    let tag = line.strip_suffix('>').and_then(|l| l.rsplit('<').next());
    let opens = line.ends_with('{')
        || tag.is_some_and(|t| {
            line.contains('<')
                && !t.starts_with(['/', '!'])
                && !t.ends_with('/')
                && !["br", "img", "hr", "input"].contains(&t.split(' ').next().unwrap_or(""))
        });
    format!("\n{indent}{}", if opens { INDENT } else { "" })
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
        assert_eq!(new_line("div {"), "\n  ");
        assert_eq!(new_line("  color: red;"), "\n  ");
        assert_eq!(new_line("  <ul class=\"a\">"), "\n    ");
        assert_eq!(new_line("<li>a</li>"), "\n");
        assert_eq!(new_line("<br>"), "\n");
        assert_eq!(new_line("a > b"), "\n");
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
