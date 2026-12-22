//! The game player: runs a session trial after trial, then sends the answers to the server.
//!
//! [`GamePlayer`] owns the [`Session`] (the engine decides levels live, the server replays
//! the same session when it is saved). Each trial is rendered by one component per kind of
//! trial — `SequenceTrial` (digits, Corsi blocks), `PatternTrial`, `NBackTrial`,
//! `OspanTrial` — which reports the student's [`Answer`] through a callback.
//!
//! Presentation uses browser timers. A timer may fire after its component was removed (the
//! student left the game), so timer callbacks only use `try_` signal methods, which do
//! nothing on disposed signals.

use crate::api::{SessionStart, start_session, submit_session};
use crate::texts::{Texts, colon, game_name, game_rules, level_label};
use jt_memory_engine::games::GameKind;
use jt_memory_engine::{
    Answer, CORSI_BLOCKS, GameId, MemorySettings, NBACK_LETTERS, NBackBlock, OSPAN_LETTERS,
    OspanItem, Session, SessionResult, Timings, Trial,
};
use jt_tool_api::ui::ErrorBox;
use jt_tool_api::{Lang, use_lang};
use leptos::prelude::*;
use std::time::Duration;

/// Runs `f` after `ms` milliseconds (browser only).
fn later(ms: u32, f: impl FnOnce() + 'static) {
    set_timeout(f, Duration::from_millis(u64::from(ms)));
}

/// Milliseconds since the page loaded (0 outside the browser).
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

/// Speech for the dual n-back letters, with a voice installed on the computer only: online
/// voices would send the letters to a third-party service.
mod speech {
    /// The best local voice (French first), if the browser has one.
    #[cfg(feature = "hydrate")]
    fn local_voice() -> Option<web_sys::SpeechSynthesisVoice> {
        use wasm_bindgen::JsCast;
        let synth = web_sys::window()?.speech_synthesis().ok()?;
        let mut fallback = None;
        for v in synth.get_voices().iter() {
            let Ok(voice) = v.dyn_into::<web_sys::SpeechSynthesisVoice>() else {
                continue;
            };
            if !voice.local_service() {
                continue;
            }
            if voice.lang().starts_with("fr") {
                return Some(voice);
            }
            fallback.get_or_insert(voice);
        }
        fallback
    }

    /// Whether letters can be spoken.
    pub fn available() -> bool {
        #[cfg(feature = "hydrate")]
        {
            local_voice().is_some()
        }
        #[cfg(not(feature = "hydrate"))]
        {
            false
        }
    }

    /// Speaks one letter (does nothing without a local voice).
    pub fn say(_letter: char) {
        #[cfg(feature = "hydrate")]
        {
            let Some(voice) = local_voice() else { return };
            let Some(synth) = web_sys::window().and_then(|w| w.speech_synthesis().ok()) else {
                return;
            };
            let Ok(u) = web_sys::SpeechSynthesisUtterance::new_with_text(&_letter.to_string())
            else {
                return;
            };
            u.set_voice(Some(&voice));
            u.set_lang(&voice.lang());
            synth.cancel();
            synth.speak(&u);
        }
    }
}

/// What the player shows.
#[derive(Debug, Clone, PartialEq)]
enum Screen {
    /// Rules and the start button.
    Intro,
    /// A trial is being played.
    Trial,
    /// Feedback after a trial: passed or not, and the level change.
    Feedback { correct: bool, change: i8 },
    /// The session is over (the result arrives from the server).
    Done,
}

/// Plays sessions of one game.
#[component]
pub fn GamePlayer(
    /// The game.
    game: GameId,
    /// The class settings (speed, session length).
    settings: MemorySettings,
    /// Called when the student goes back to the menu.
    on_exit: Callback<()>,
    /// Incremented after a saved session, so the menu reloads the student's results.
    refresh: RwSignal<u32>,
) -> impl IntoView {
    let lang = use_lang();
    let t = crate::texts::texts(lang);
    let timings = settings.timings();
    let length = settings.session_length(game);
    let speak = settings.speak_letters;

    let screen = RwSignal::new(Screen::Intro);
    let session = RwSignal::new(None::<Session>);
    let start_info = StoredValue::new(None::<SessionStart>);
    let answers = StoredValue::new(Vec::<Answer>::new());
    let started_at = StoredValue::new(0.0_f64);
    let trial_key = RwSignal::new(0usize);
    let result = RwSignal::new(None::<SessionResult>);
    let error = RwSignal::new(None::<String>);

    let start = Action::new(move |_: &()| async move {
        error.set(None);
        match start_session(game).await {
            Ok(info) => {
                start_info.set_value(Some(info));
                answers.set_value(Vec::new());
                session.set(Some(Session::new(game, info.seed, info.start_level)));
                result.set(None);
                started_at.set_value(now_ms());
                trial_key.update(|k| *k += 1);
                screen.set(Screen::Trial);
            }
            Err(e) => error.set(Some(e.message(lang))),
        }
    });

    let save = Action::new(move |_: &()| async move {
        let Some(info) = start_info.get_value() else {
            return;
        };
        let duration = (now_ms() - started_at.get_value()).max(0.0) as u32;
        match submit_session(
            game,
            info.seed,
            info.start_level,
            answers.get_value(),
            duration,
        )
        .await
        {
            Ok(r) => {
                result.set(Some(r));
                refresh.update(|n| *n += 1);
            }
            Err(e) => error.set(Some(e.message(lang))),
        }
    });

    let on_answer = Callback::new(move |answer: Answer| {
        let Some(before) = session.with_untracked(|s| s.as_ref().map(Session::level)) else {
            return;
        };
        let graded = session
            .try_update(|s| s.as_mut().map(|s| s.submit(&answer)))
            .flatten();
        let Some(Ok(r)) = graded else { return };
        answers.update_value(|a| a.push(answer));
        let after = session.with_untracked(|s| s.as_ref().map_or(before, Session::level));
        screen.set(Screen::Feedback {
            correct: r.correct,
            change: (i16::from(after) - i16::from(before)).signum() as i8,
        });
        let done = answers.with_value(Vec::len) >= length;
        later(1100, move || {
            if done {
                screen.try_set(Screen::Done);
                save.dispatch(());
            } else {
                trial_key.try_update(|k| *k += 1);
                screen.try_set(Screen::Trial);
            }
        });
    });

    let header = move || {
        session.with(|s| {
            s.as_ref().map(|s| {
                let unit = if game.is_nback() { t.block } else { t.trial };
                let n = (s.answered() + 1).min(length);
                view! {
                    <div class="memory-status">
                        <span>{format!("{unit} {n}/{length}")}</span>
                        <span>{format!("{}{} {}", t.level, colon(lang), level_label(game, s.level(), lang))}</span>
                    </div>
                }
            })
        })
    };

    let body = move || match screen.get() {
        Screen::Intro => view! {
            <div class="memory-intro">
                <p>{game_rules(game, lang)}</p>
                <button class="button" disabled=move || start.pending().get()
                    on:click=move |_| { start.dispatch(()); }>{t.start}</button>
            </div>
        }
        .into_any(),
        Screen::Trial => {
            // Re-rendered for every trial thanks to `trial_key`.
            trial_key.track();
            let Some(trial) = session.with_untracked(|s| s.as_ref().map(Session::trial)) else {
                return ().into_any();
            };
            trial_view(game, trial, timings, speak, on_answer, t)
        }
        Screen::Feedback { correct, change } => view! {
            <div class="memory-feedback" class:ok=correct class:ko=!correct>
                <p class="memory-feedback-mark">{if correct { "✓" } else { "✗" }}</p>
                <p>{if correct { t.correct } else { t.wrong }}</p>
                {(change != 0).then(|| view! {
                    <p class="muted">{if change > 0 { t.level_up } else { t.level_down }}</p>
                })}
            </div>
        }
        .into_any(),
        Screen::Done => view! {
            {move || match result.get() {
                None => view! { <p class="muted">{t.saving}</p> }.into_any(),
                Some(r) => result_view(game, r, t, lang).into_any(),
            }}
            <div class="actions">
                <button class="button" on:click=move |_| { start.dispatch(()); }>{t.again}</button>
                <button class="button secondary" on:click=move |_| on_exit.run(())>{t.back}</button>
            </div>
        }
        .into_any(),
    };

    view! {
        <div class="memory-player">
            <p><a href="" on:click=move |ev| { ev.prevent_default(); on_exit.run(()); }>{"← "}{t.back}</a></p>
            <h2>{game_name(game, lang)}</h2>
            {header}
            {body}
            <ErrorBox message=error/>
        </div>
    }
}

/// The result screen of a session.
fn result_view(game: GameId, r: SessionResult, t: &'static Texts, lang: Lang) -> impl IntoView {
    let best = if r.best_level == 0 {
        "—".to_string()
    } else {
        level_label(game, r.best_level, lang)
    };
    view! {
        <div class="memory-result">
            <h3>{t.result_title}</h3>
            <p class="memory-result-best">{t.result_best} " " <strong>{best}</strong></p>
            <p>{format!("{} {:.0} %", t.result_accuracy, r.accuracy * 100.0)}</p>
            {r.math_accuracy.map(|m| view! {
                <p>{format!("{} {:.0} %", t.result_math, m * 100.0)}</p>
                {(m < 0.85).then(|| view! { <p class="warning">{t.math_warning}</p> })}
            })}
            <p class="muted">{t.result_next} " " {level_label(game, r.final_level, lang)}</p>
        </div>
    }
}

/// The component for one trial.
fn trial_view(
    game: GameId,
    trial: Trial,
    timings: Timings,
    speak: bool,
    on_answer: Callback<Answer>,
    t: &'static Texts,
) -> AnyView {
    match trial {
        Trial::Sequence { items } => {
            let blocks = game.kind() == GameKind::BlockSequence;
            view! { <SequenceTrial items blocks timings on_answer t/> }.into_any()
        }
        Trial::Pattern { side, cells } => {
            view! { <PatternTrial side cells timings on_answer t/> }.into_any()
        }
        Trial::NBack(block) => view! { <NBackTrial block timings speak on_answer t/> }.into_any(),
        Trial::OperationSpan { items } => {
            view! { <OspanTrial items timings on_answer t/> }.into_any()
        }
    }
}

/// Digits or Corsi blocks shown one by one, then recalled.
#[component]
fn SequenceTrial(
    items: Vec<u8>,
    /// Corsi blocks (true) or digits.
    blocks: bool,
    timings: Timings,
    on_answer: Callback<Answer>,
    t: &'static Texts,
) -> impl IntoView {
    let len = items.len();
    let shown = RwSignal::new(None::<u8>);
    let answering = RwSignal::new(false);
    let given = RwSignal::new(Vec::<u8>::new());
    let flash = RwSignal::new(None::<u8>);

    // Schedule the whole presentation at once: item i appears at `lead + i * step`.
    let presented = StoredValue::new(false);
    Effect::new(move |_| {
        if presented.get_value() {
            return;
        }
        presented.set_value(true);
        let lead = 700;
        let step = timings.item_ms + timings.gap_ms;
        for (i, item) in items.iter().copied().enumerate() {
            let at = lead + i as u32 * step;
            later(at, move || {
                shown.try_set(Some(item));
            });
            later(at + timings.item_ms, move || {
                shown.try_set(None);
            });
        }
        later(lead + len as u32 * step, move || {
            answering.try_set(true);
        });
    });

    let push = move |item: u8| {
        if !answering.get_untracked() || given.with_untracked(Vec::len) >= len {
            return;
        }
        given.update(|g| g.push(item));
        flash.set(Some(item));
        later(200, move || {
            flash.try_set(None);
        });
        if given.with_untracked(Vec::len) == len {
            let answer = Answer::Sequence(given.get_untracked());
            later(250, move || on_answer.run(answer));
        }
    };
    let erase = move || {
        if answering.get_untracked() {
            given.update(|g| {
                g.pop();
            });
        }
    };

    if !blocks {
        let handle = window_event_listener(leptos::ev::keydown, move |ev| {
            let key = ev.key();
            if let Some(d) = key
                .chars()
                .next()
                .filter(|_| key.len() == 1)
                .and_then(|c| c.to_digit(10))
            {
                ev.prevent_default();
                push(d as u8);
            } else if key == "Backspace" {
                ev.prevent_default();
                erase();
            }
        });
        on_cleanup(move || handle.remove());
    }

    let prompt = move || {
        if answering.get() {
            t.your_turn
        } else {
            t.watch
        }
    };

    let stage = if blocks {
        let rects = CORSI_BLOCKS
            .iter()
            .enumerate()
            .map(|(i, (x, y))| {
                let i = i as u8;
                view! {
                    <rect class="corsi-block" x=f32::from(*x) - 6.0 y=f32::from(*y) - 6.0 width="12" height="12" rx="1.5"
                        class:lit=move || shown.get() == Some(i) || flash.get() == Some(i)
                        class:active=move || answering.get()
                        on:click=move |_| push(i)/>
                }
            })
            .collect_view();
        view! {
            <svg class="corsi-board" viewBox="0 0 100 75" role="img">{rects}</svg>
        }
        .into_any()
    } else {
        let keypad = (1..=9u8)
            .chain(std::iter::once(0))
            .map(|d| {
                view! {
                    <button class="memory-key" disabled=move || !answering.get() on:click=move |_| push(d)>{d}</button>
                }
            })
            .collect_view();
        view! {
            <div class="digit-display" aria-live="polite">
                {move || shown.get().map(|d| d.to_string()).unwrap_or_default()}
            </div>
            <div class="digit-answer">
                {move || {
                    let g = given.get();
                    (0..len).map(|i| view! {
                        <span class="digit-slot">{g.get(i).map(u8::to_string).unwrap_or_default()}</span>
                    }).collect_view()
                }}
            </div>
            <div class="memory-keypad">
                {keypad}
                <button class="memory-key wide" disabled=move || !answering.get() on:click=move |_| erase()>{t.erase}</button>
            </div>
        }
        .into_any()
    };

    view! {
        <p class="memory-prompt">{prompt}</p>
        {stage}
    }
}

/// Cells of a grid lit together, then clicked.
#[component]
fn PatternTrial(
    side: u8,
    cells: Vec<u8>,
    timings: Timings,
    on_answer: Callback<Answer>,
    t: &'static Texts,
) -> impl IntoView {
    let count = cells.len();
    let showing = RwSignal::new(false);
    let answering = RwSignal::new(false);
    let chosen = RwSignal::new(Vec::<u8>::new());
    let lit = StoredValue::new(cells);

    let presented = StoredValue::new(false);
    Effect::new(move |_| {
        if presented.get_value() {
            return;
        }
        presented.set_value(true);
        let lead = 600;
        let visible = timings.pattern_base_ms + timings.pattern_per_cell_ms * count as u32;
        later(lead, move || {
            showing.try_set(true);
        });
        later(lead + visible, move || {
            showing.try_set(false);
            answering.try_set(true);
        });
    });

    let toggle = move |cell: u8| {
        if !answering.get_untracked() {
            return;
        }
        chosen.update(|c| {
            if let Some(i) = c.iter().position(|x| *x == cell) {
                c.remove(i);
            } else {
                c.push(cell);
            }
        });
        if chosen.with_untracked(Vec::len) == count {
            answering.set(false);
            let answer = Answer::Pattern(chosen.get_untracked());
            later(300, move || on_answer.run(answer));
        }
    };

    let grid = (0..side * side)
        .map(|cell| {
            view! {
                <button class="matrix-cell"
                    class:lit=move || showing.get() && lit.with_value(|l| l.contains(&cell))
                    class:chosen=move || chosen.with(|c| c.contains(&cell))
                    disabled=move || !answering.get()
                    on:click=move |_| toggle(cell)></button>
            }
        })
        .collect_view();
    view! {
        <p class="memory-prompt">{move || if answering.get() { t.your_turn } else { t.watch }}</p>
        <div class="matrix-grid" style:grid-template-columns=format!("repeat({side}, 1fr)")>{grid}</div>
        <p class="muted small">{move || format!("{}/{count}", chosen.with(Vec::len))}</p>
    }
}

/// One n-back block: a stimulus every few seconds, the student presses on matches.
#[component]
fn NBackTrial(
    block: NBackBlock,
    timings: Timings,
    /// Read the letters aloud (dual n-back) if a local voice exists.
    speak: bool,
    on_answer: Callback<Answer>,
    t: &'static Texts,
) -> impl IntoView {
    let len = block.len();
    let dual = !block.letters.is_empty();
    let n = block.n;
    let running = RwSignal::new(false);
    let step = RwSignal::new(None::<usize>);
    let visible = RwSignal::new(false);
    let pos_pressed = StoredValue::new(vec![false; len]);
    let letter_pressed = StoredValue::new(vec![false; if dual { len } else { 0 }]);
    // Which buttons are pressed during the current step (for visual feedback only).
    let pressed_now = RwSignal::new((false, false));
    let spoken = RwSignal::new(false);
    let block = StoredValue::new(block);

    let begin = move || {
        if running.get_untracked() {
            return;
        }
        running.set(true);
        let use_voice = dual && speak && speech::available();
        spoken.set(use_voice);
        for i in 0..len {
            let at = i as u32 * timings.nback_step_ms;
            later(at, move || {
                step.try_set(Some(i));
                visible.try_set(true);
                pressed_now.try_set((false, false));
                if use_voice
                    && let Some(l) = block
                        .try_with_value(|b| b.letters.get(i).copied())
                        .flatten()
                {
                    speech::say(NBACK_LETTERS[usize::from(l)]);
                }
            });
            later(at + timings.nback_stimulus_ms, move || {
                visible.try_set(false);
            });
        }
        later(len as u32 * timings.nback_step_ms, move || {
            let (Some(position), Some(letter)) =
                (pos_pressed.try_get_value(), letter_pressed.try_get_value())
            else {
                return;
            };
            on_answer.run(Answer::NBack { position, letter });
        });
    };

    let press = move |letter: bool| {
        let Some(i) = step.get_untracked() else {
            return;
        };
        if letter {
            if !dual {
                return;
            }
            letter_pressed.update_value(|p| p[i] = true);
            pressed_now.update(|p| p.1 = true);
        } else {
            pos_pressed.update_value(|p| p[i] = true);
            pressed_now.update(|p| p.0 = true);
        }
    };

    let handle = window_event_listener(leptos::ev::keydown, move |ev| {
        match ev.key().as_str() {
            "a" | "A" | "q" | "Q" => press(false), // Q: the same physical key on AZERTY
            "l" | "L" => press(true),
            " " | "Enter" if !running.get_untracked() => begin(),
            _ => return,
        }
        ev.prevent_default();
    });
    on_cleanup(move || handle.remove());

    let cells = (0..9u8)
        .map(|cell| {
            let content = move || {
                if cell == 4 {
                    return "+".to_string();
                }
                let (Some(i), true) = (step.get(), visible.get()) else {
                    return String::new();
                };
                block.with_value(|b| {
                    if b.positions[i] != cell || spoken.get() {
                        String::new()
                    } else {
                        b.letters
                            .get(i)
                            .map(|l| NBACK_LETTERS[usize::from(*l)].to_string())
                            .unwrap_or_default()
                    }
                })
            };
            view! {
                <div class="nback-cell" class:centre=cell == 4
                    class:lit=move || visible.get() && step.get().is_some_and(|i| block.with_value(|b| b.positions[i] == cell))>
                    {content}
                </div>
            }
        })
        .collect_view();

    view! {
        {move || (!running.get()).then(|| view! {
            <div class="memory-intro">
                <p><strong>{format!("n = {n}")}</strong></p>
                <p class="muted small">{t.nback_keys}</p>
                <button class="button" on:click=move |_| begin()>{t.block_start}</button>
            </div>
        })}
        <div class="nback-grid" class:hidden=move || !running.get()>{cells}</div>
        <div class="nback-buttons" class:hidden=move || !running.get()>
            <button class="button" class:pressed=move || pressed_now.get().0 on:click=move |_| press(false)>
                {t.position_match} " (A)"
            </button>
            {dual.then(|| view! {
                <button class="button" class:pressed=move || pressed_now.get().1 on:click=move |_| press(true)>
                    {t.letter_match} " (L)"
                </button>
            })}
        </div>
        <p class="muted small">
            {move || step.get().map(|i| format!("{}/{len}", i + 1)).unwrap_or_default()}
        </p>
    }
}

/// Operation span: judge an equation, see a letter, repeat; then recall the letters.
#[component]
fn OspanTrial(
    items: Vec<OspanItem>,
    timings: Timings,
    on_answer: Callback<Answer>,
    t: &'static Texts,
) -> impl IntoView {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Phase {
        Equation(usize),
        Letter(usize),
        Recall,
    }
    let count = items.len();
    let items = StoredValue::new(items);
    let phase = RwSignal::new(Phase::Equation(0));
    let judgments = StoredValue::new(Vec::<Option<bool>>::new());
    let recall = RwSignal::new(Vec::<u8>::new());

    // Moves on from equation `i` (judged or timed out) to its letter, then to the next
    // equation or the recall screen.
    let advance = move |i: usize, judgment: Option<bool>| {
        if phase.get_untracked() != Phase::Equation(i) {
            return; // already answered (a late timeout)
        }
        judgments.update_value(|j| j.push(judgment));
        phase.set(Phase::Letter(i));
        later(timings.item_ms, move || {
            phase.try_set(if i + 1 < count {
                Phase::Equation(i + 1)
            } else {
                Phase::Recall
            });
        });
    };
    // A time limit per equation, as in the automated OSPAN.
    Effect::new(move |_| {
        if let Phase::Equation(i) = phase.get() {
            later(timings.equation_ms, move || {
                if phase.try_get_untracked() == Some(Phase::Equation(i)) {
                    advance(i, None);
                }
            });
        }
    });

    let pick = move |letter: u8| {
        if phase.get_untracked() == Phase::Recall && recall.with_untracked(Vec::len) < count {
            recall.update(|r| r.push(letter));
        }
    };
    let submit = move || {
        if phase.get_untracked() == Phase::Recall {
            on_answer.run(Answer::OperationSpan {
                judgments: judgments.get_value(),
                recall: recall.get_untracked(),
            });
        }
    };

    let handle = window_event_listener(leptos::ev::keydown, move |ev| {
        let key = ev.key().to_uppercase();
        match phase.get_untracked() {
            Phase::Recall => {
                if key == "BACKSPACE" {
                    recall.update(|r| {
                        r.pop();
                    });
                } else if key == "ENTER" {
                    submit();
                } else if let Some(i) = OSPAN_LETTERS.iter().position(|l| key == l.to_string()) {
                    pick(i as u8);
                } else {
                    return;
                }
                ev.prevent_default();
            }
            Phase::Equation(_) | Phase::Letter(_) => {}
        }
    });
    on_cleanup(move || handle.remove());

    move || match phase.get() {
        Phase::Equation(i) => {
            let eq = items.with_value(|it| it[i].equation);
            view! {
                <p class="muted small">{format!("{}/{count}", i + 1)}</p>
                <p class="ospan-equation">{eq.text()} " ?"</p>
                <div class="actions">
                    <button class="button" on:click=move |_| advance(i, Some(true))>{t.eq_true}</button>
                    <button class="button" on:click=move |_| advance(i, Some(false))>{t.eq_false}</button>
                </div>
            }
            .into_any()
        }
        Phase::Letter(i) => {
            let letter = items.with_value(|it| OSPAN_LETTERS[usize::from(it[i].letter)]);
            view! { <p class="ospan-letter">{letter.to_string()}</p> }.into_any()
        }
        Phase::Recall => {
            let buttons = OSPAN_LETTERS
                .iter()
                .enumerate()
                .map(|(i, l)| {
                    view! { <button class="memory-key" on:click=move |_| pick(i as u8)>{l.to_string()}</button> }
                })
                .collect_view();
            view! {
                <p class="memory-prompt">{t.recall_letters}</p>
                <div class="digit-answer">
                    {move || {
                        let r = recall.get();
                        (0..count).map(|i| view! {
                            <span class="digit-slot">
                                {r.get(i).map(|l| OSPAN_LETTERS[usize::from(*l)].to_string()).unwrap_or_default()}
                            </span>
                        }).collect_view()
                    }}
                </div>
                <div class="memory-keypad letters">{buttons}</div>
                <div class="actions">
                    <button class="button secondary" on:click=move |_| recall.update(|r| { r.pop(); })>{t.erase}</button>
                    <button class="button" on:click=move |_| submit()>{t.submit}</button>
                </div>
            }
            .into_any()
        }
    }
}
