//! The speed test: options, text, results, and the list of past tests (also shown to the
//! teacher).
//!
//! The rules are in `jt_typing_engine::speed`. This module turns keys into keystrokes, keeps
//! the clock of timed tests and shows the words.

use crate::api::{LessonListData, submit_speed_test};
use crate::records::TestEntry;
use crate::texts::Texts;
use jt_tool_api::i18n::format_date;
use jt_tool_api::ui::{Card, ErrorBox};
use jt_tool_api::{AppError, Lang};
use jt_typing_engine::speed::{BACKSPACE, DELETE_WORD, quote};
use jt_typing_engine::{Keystroke, Mode, QuoteLength, SpeedStats, SpeedTest};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::time::Duration;

/// Words drawn after the current one.
const AHEAD: usize = 60;
/// Durations offered, in seconds.
const TIMES: [u16; 4] = [15, 30, 60, 120];
/// Numbers of words offered.
const COUNTS: [u16; 4] = [10, 25, 50, 100];
/// Lengths of quotation offered.
const LENGTHS: [QuoteLength; 3] = [QuoteLength::Short, QuoteLength::Medium, QuoteLength::Long];

/// What the student chose.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Choice {
    Time(u16),
    Words(u16),
    Quote(QuoteLength),
}

impl Choice {
    fn mode(self, seed: u32) -> Mode {
        match self {
            Choice::Time(s) => Mode::Time(s),
            Choice::Words(n) => Mode::Words(n),
            Choice::Quote(l) => l.pick(seed),
        }
    }
}

/// Milliseconds since the page was opened, on the same clock as the keyboard events (0 on
/// the server, where nobody types).
fn now_ms() -> f64 {
    #[cfg(feature = "hydrate")]
    {
        web_sys::window()
            .and_then(|w| w.performance())
            .map_or(0.0, |p| p.now())
    }
    #[cfg(not(feature = "hydrate"))]
    {
        0.0
    }
}

/// A new text each time: the microsecond of the click is random enough.
fn new_seed() -> u32 {
    ((now_ms() * 1_000.0) % f64::from(u32::MAX)) as u32
}

/// Name of a kind of test, such as "30 s" or "25 mots".
pub fn mode_name(mode: Mode, t: &Texts) -> String {
    match mode {
        Mode::Time(s) => format!("{s} {}", t.seconds),
        Mode::Words(n) => format!("{n} {}", t.words_unit),
        Mode::Quote(id) => {
            let source = quote(id).map_or("—", |q| q.source);
            format!("{} : {source}", t.speed_quote)
        }
    }
}

/// The options, the test and the student's past tests.
#[component]
pub fn SpeedPage(
    /// The student's progress and latest tests.
    progress: Resource<Result<LessonListData, AppError>>,
    /// Incremented to load `progress` again.
    refresh: RwSignal<u32>,
    /// The texts.
    t: &'static Texts,
    /// The language, for error messages.
    lang: Lang,
) -> impl IntoView {
    let choice = RwSignal::new(Choice::Time(30));
    view! {
        <Options choice t/>
        // A new test for each choice.
        {move || {
            let choice = choice.get();
            view! { <Player choice progress refresh t lang/> }
        }}
        <Card title=t.my_tests>
            <Transition fallback=move || view! { <p class="muted">{t.loading}</p> }>
                {move || Suspend::new(async move {
                    match progress.await {
                        Ok(d) => view! { <TestList tests=d.tests t/> }.into_any(),
                        Err(e) => view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
                    }
                })}
            </Transition>
        </Card>
    }
}

#[component]
fn Options(choice: RwSignal<Choice>, t: &'static Texts) -> impl IntoView {
    let button = move |c: Choice, label: String| {
        view! {
            <button aria-pressed=move || (choice.get() == c).to_string() on:click=move |_| choice.set(c)>{label}</button>
        }
    };
    // Any other number, kept in its range.
    let custom = move |make: fn(u16) -> Choice,
                       range: std::ops::RangeInclusive<u16>,
                       label: &str| {
        let (min, max) = (*range.start(), *range.end());
        let set = move |ev| {
            if let Ok(n) = event_target_value(&ev).parse::<u16>() {
                let n = n.clamp(min, max);
                event_target::<web_sys::HtmlInputElement>(&ev).set_value(&n.to_string());
                choice.set(make(n));
            }
        };
        view! {
            <label class="small">{t.speed_custom} " "
                <input type="number" min=min.to_string() max=max.to_string() placeholder=format!("{min}-{max}")
                    aria-label=format!("{} ({min}-{max})", label)
                    on:change=set/>
            </label>
        }
    };
    view! {
        <div class="speed-options">
            <div><strong>{t.speed_time}</strong>
                {TIMES.map(|s| button(Choice::Time(s), format!("{s} {}", t.seconds))).collect_view()}
                {custom(Choice::Time, Mode::TIME, t.speed_time)}</div>
            <div><strong>{t.speed_words}</strong>
                {COUNTS.map(|n| button(Choice::Words(n), n.to_string())).collect_view()}
                {custom(Choice::Words, Mode::WORDS, t.speed_words)}</div>
            <div><strong>{t.speed_quote}</strong>
                {LENGTHS.map(|l| button(Choice::Quote(l), match l {
                    QuoteLength::Short => t.quote_short,
                    QuoteLength::Medium => t.quote_medium,
                    QuoteLength::Long => t.quote_long,
                }.to_string())).collect_view()}</div>
        </div>
    }
}

/// One test after another, all of the same kind.
#[component]
fn Player(
    choice: Choice,
    progress: Resource<Result<LessonListData, AppError>>,
    refresh: RwSignal<u32>,
    t: &'static Texts,
    lang: Lang,
) -> impl IntoView {
    let fresh = move || {
        let seed = new_seed();
        (choice.mode(seed), seed)
    };
    let text = RwSignal::new(fresh());
    let test = RwSignal::new(text.with_untracked(|(m, s)| SpeedTest::new(*m, *s)));
    let origin = StoredValue::new(None::<f64>);
    let elapsed = RwSignal::new(0u32);
    let result = RwSignal::new(None::<(SpeedStats, bool)>);
    let error = RwSignal::new(None::<String>);
    let finished = Memo::new(move |_| test.with(SpeedTest::is_finished));

    let submit = Action::new(move |_: &()| {
        let (mode, seed) = text.get_untracked();
        let keys = test.with_untracked(|s| s.keys().to_vec());
        error.set(None);
        async move {
            match submit_speed_test(mode, seed, keys).await {
                Ok(s) => {
                    let best = progress
                        .get_untracked()
                        .and_then(Result::ok)
                        .and_then(|d| d.progress.tests)
                        .map(|b| b.best_wpm);
                    let record = best.is_some_and(|b| s.wpm > b);
                    result.set(Some((s, record)));
                    refresh.update(|n| *n += 1);
                }
                Err(e) => error.set(Some(e.message(lang))),
            }
        }
    });
    let restart = move || {
        text.set(fresh());
        test.set(text.with_untracked(|(m, s)| SpeedTest::new(*m, *s)));
        origin.set_value(None);
        elapsed.set(0);
        result.set(None);
        error.set(None);
        // The button may have been reached by scrolling: show the text again.
        window().scroll_to_with_x_and_y(0.0, 0.0);
    };

    let keys = window_event_listener(leptos::ev::keydown, move |ev| {
        // The number fields of the options keep their keys.
        if event_target::<web_sys::Element>(&ev).tag_name() == "INPUT" {
            return;
        }
        let key = ev.key();
        if key == "Escape" && !submit.pending().get_untracked() {
            restart();
            return;
        }
        if finished.get_untracked() {
            return;
        }
        // AltGr reports Ctrl+Alt on Windows: that is typing, other shortcuts are not.
        let ctrl = ev.ctrl_key() && !ev.alt_key();
        let ch = match key.as_str() {
            "Backspace" if ctrl => DELETE_WORD,
            "Backspace" => BACKSPACE,
            _ if ctrl || ev.meta_key() => return,
            "Dead" => {
                ev.prevent_default();
                return;
            }
            _ => {
                let mut chars = key.chars();
                let (Some(c), None) = (chars.next(), chars.next()) else {
                    return; // Shift, Tab, arrows…
                };
                c
            }
        };
        ev.prevent_default();
        // Otherwise Space would also press the option that was just clicked.
        if let Some(e) = event_target::<web_sys::Element>(&ev).dyn_ref::<web_sys::HtmlElement>() {
            let _ = e.blur();
        }
        let now = ev.time_stamp();
        let start = origin.get_value().unwrap_or(now);
        let stroke = Keystroke {
            ch,
            at_ms: (now - start).max(0.0) as u32,
        };
        if test.try_update(|s| s.press(stroke)) == Some(true) {
            origin.set_value(Some(start));
        }
        if test.with_untracked(SpeedTest::is_finished) {
            submit.dispatch(());
        }
    });
    on_cleanup(move || keys.remove());

    // The clock: a timed test also ends when nobody types.
    let clock = set_interval_with_handle(
        move || {
            let Some(start) = origin.get_value() else {
                return;
            };
            if finished.get_untracked() {
                return;
            }
            let ms = (now_ms() - start).max(0.0) as u32;
            elapsed.set(ms);
            if text.get_untracked().0.limit_ms().is_some_and(|l| ms >= l) {
                test.update(SpeedTest::time_over);
                submit.dispatch(());
            }
        },
        Duration::from_millis(100),
    );
    on_cleanup(move || {
        if let Ok(c) = clock {
            c.clear();
        }
    });

    let live = move || {
        let ms = elapsed.get();
        let (count, s) = test.with(|s| {
            let words = format!("{}/{}", s.current(), s.words().len());
            (words, s.stats_at(ms))
        });
        let count = match text.get().0.limit_ms() {
            Some(l) => format!("{} s", l.saturating_sub(ms).div_ceil(1_000)),
            None => count,
        };
        // The first second would show absurd speeds.
        let speed = if ms < 1_500 {
            "—".to_string()
        } else {
            format!("{:.0}", s.wpm)
        };
        view! {
            <strong>{count}</strong>
            <span>{t.wpm} " " {speed}</span>
            <span>{t.accuracy} " " {format!("{:.0} %", s.accuracy * 100.0)}</span>
        }
    };
    let number = |label: &'static str, value: String| {
        view! { <div><span class="muted">{label}</span><strong>{value}</strong></div> }
    };
    let outcome = move || {
        result.get().map(|(s, record)| view! {
            <div class="typing-result card" role="status">
                {record.then(|| view! { <p class="stars">"★ " {t.speed_record}</p> })}
                <div class="speed-numbers">
                    {number(t.wpm, format!("{:.0}", s.wpm))}
                    {number(t.accuracy, format!("{:.0} %", s.accuracy * 100.0))}
                    {number(t.speed_raw, format!("{:.0}", s.raw_wpm))}
                    {number(t.errors, s.errors.to_string())}
                    {number(t.speed_duration, format!("{:.0} s", f64::from(s.duration_ms) / 1_000.0))}
                </div>
                <p class="muted small">{mode_name(text.get_untracked().0, t)}</p>
                <div class="actions"><button class="button" on:click=move |_| restart()>{t.speed_new}</button></div>
            </div>
        })
    };
    view! {
        <ErrorBox message=Signal::derive(move || error.get())/>
        {move || error.get().is_some().then(|| view! {
            <button class="button" on:click=move |_| { submit.dispatch(()); }>{t.speed_retry}</button>
        })}
        {move || if result.with(Option::is_some) {
            outcome().into_any()
        } else {
            view! {
                <section class="card">
                    <div class="speed-live">{live}
                        {move || submit.pending().get().then(|| view! { <span>{t.saving}</span> })}
                    </div>
                    {move || {
                        text.track();
                        view! { <WordsView test/> }
                    }}
                    <p class="muted small">{t.speed_hint}</p>
                </section>
            }.into_any()
        }}
    }
}

/// The text. Each word is redrawn only when it changes; the current line stays in second
/// position.
#[component]
fn WordsView(test: RwSignal<SpeedTest>) -> impl IntoView {
    let area = NodeRef::<leptos::html::Div>::new();
    let current = Memo::new(move |_| test.with(SpeedTest::current));
    // Drawn in groups, so that the list is not extended at every word.
    let shown = Memo::new(move |_| {
        let total = test.with(|s| s.words().len());
        ((current.get() / 20) * 20 + AHEAD).min(total)
    });
    Effect::new(move |_| {
        let i = current.get();
        let Some(area) = area.get() else { return };
        let Some(word) = area.children().item(i as u32) else {
            return;
        };
        if let Some(word) = word.dyn_ref::<web_sys::HtmlElement>() {
            area.set_scroll_top((word.offset_top() - word.offset_height()).max(0));
        }
    });
    view! {
        <div class="speed-text" node_ref=area>
            <For each=move || 0..shown.get() key=|i| *i children=move |i| view! { <WordView test current i/> }/>
        </div>
    }
}

#[component]
fn WordView(test: RwSignal<SpeedTest>, current: Memo<usize>, i: usize) -> impl IntoView {
    let word: Vec<char> = test.with_untracked(|s| s.words().get(i).cloned().unwrap_or_default());
    let typed = Memo::new(move |_| test.with(|s| s.typed(i).map(<[char]>::to_vec)));
    let is_current = Memo::new(move |_| current.get() == i);
    let expected = word.clone();
    let wrong =
        move || !is_current.get() && typed.with(|t| t.as_ref().is_some_and(|t| *t != expected));
    let letters = move || {
        let typed = typed.get().unwrap_or_default();
        let caret = is_current.get().then_some(typed.len());
        let n = word.len().max(typed.len());
        (0..n)
            .map(|k| {
                let expected = word.get(k);
                let class = match typed.get(k) {
                    Some(c) if Some(c) == expected => "right",
                    Some(_) => "bad",
                    None => "",
                };
                // What was asked stays readable; letters in excess are added after it.
                let c = expected.or(typed.get(k)).copied().unwrap_or(' ');
                view! {
                    <span class=class class:caret=caret == Some(k) class:caret-end=caret == Some(n) && k + 1 == n>{c.to_string()}</span>
                }
            })
            .collect_view()
    };
    view! { <span class="speed-word" class:wrong=wrong>{letters}</span> }
}

/// Past tests: a curve of the speed and a table, latest first.
#[component]
pub fn TestList(
    /// The tests, oldest first.
    tests: Vec<TestEntry>,
    /// The texts.
    t: &'static Texts,
) -> impl IntoView {
    if tests.is_empty() {
        return view! { <p class="muted">{t.no_tests}</p> }.into_any();
    }
    let chart = (tests.len() > 1).then(|| {
        let top = tests.iter().map(|x| x.wpm).fold(10.0, f64::max);
        let step = 100.0 / (tests.len() - 1) as f64;
        let points: Vec<String> = tests
            .iter()
            .enumerate()
            .map(|(i, x)| format!("{:.2},{:.2}", i as f64 * step, 38.0 - x.wpm / top * 36.0))
            .collect();
        view! {
            <div class="speed-chart-box">
                <div><span>{format!("{top:.0} {}", t.wpm)}</span><span>"0"</span></div>
                <svg class="speed-chart" viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden="true">
                    <line x1="0" x2="100" y1="2" y2="2"/><line x1="0" x2="100" y1="38" y2="38"/>
                    <polyline points=points.join(" ")/>
                </svg>
            </div>
        }
    });
    let rows = tests
        .iter()
        .rev()
        .map(|x| {
            view! {
                <tr>
                    <td>{format_date(x.at)}</td>
                    <td>{mode_name(x.mode, t)}</td>
                    <td><strong>{format!("{:.0}", x.wpm)}</strong></td>
                    <td>{format!("{:.0}", x.raw_wpm)}</td>
                    <td>{format!("{:.0} %", x.accuracy * 100.0)}</td>
                    <td>{x.errors}</td>
                    <td>{format!("{:.0} s", f64::from(x.duration_ms) / 1_000.0)}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        {chart}
        <div class="speed-list">
            <table class="table">
                <thead><tr>
                    <th>{t.col_date}</th><th>{t.col_test}</th><th>{t.wpm}</th><th>{t.speed_raw}</th>
                    <th>{t.accuracy}</th><th>{t.errors}</th><th>{t.speed_duration}</th>
                </tr></thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
        <p class="muted small">{t.speed_note}</p>
    }
    .into_any()
}
