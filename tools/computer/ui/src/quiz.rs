//! Exercises made of questions: on a scene, or with buttons.

use crate::art::plug;
use crate::pages::Shared;
use crate::result::{Finished, new_seed, now_ms};
use crate::scene::{Marks, SceneView};
use crate::texts as t;
use jt_computer_engine::quiz::{Question, Session, cable_scene};
use jt_computer_engine::{ACTIVITIES, Answers, Kind, Tr, parts};
use leptos::prelude::*;

/// What the student just answered.
#[derive(Debug, Clone, PartialEq)]
struct Feedback {
    question: Question,
    picked: String,
    right: bool,
}

/// An exercise made of questions.
#[component]
pub fn QuizView(
    /// Position of the exercise.
    index: usize,
    /// The page's state.
    shared: Shared,
) -> impl IntoView {
    let fr = shared.fr;
    let activity = &ACTIVITIES[index];
    let kind = activity.kind;
    let seed = new_seed();
    let started = now_ms();
    let session = RwSignal::new(Session::new(activity.questions(seed)));
    // The question shown: it only changes with the "continue" button, not with the answer.
    let question = RwSignal::new(session.with_untracked(|s| s.current().cloned()));
    let feedback = RwSignal::new(None::<Feedback>);
    let picks = StoredValue::new(Vec::<String>::new());
    let marks = Marks::default();
    let scene = match kind {
        Kind::Locate(s) | Kind::Name(s) | Kind::Role(s) => Some(s),
        Kind::Cables(_) => Some(cable_scene()),
        _ => None,
    };
    let by_clicking = matches!(kind, Kind::Locate(_) | Kind::Role(_) | Kind::Cables(_));
    marks
        .lit
        .set(question.with_untracked(|q| q.as_ref().and_then(|q| q.shown)));

    let answer = move |id: &str| {
        if feedback.with_untracked(Option::is_some) {
            return;
        }
        let Some(q) = question.get_untracked() else {
            return;
        };
        picks.update_value(|p| p.push(id.to_string()));
        let right = session.try_update(|s| s.answer(id)).unwrap_or(false);
        if scene.is_some() {
            marks.lit.set(None);
            if right {
                // Several ports may fit: mark the one that was chosen.
                marks.good.set(q.answers.iter().copied().find(|a| *a == id));
            } else {
                marks.good.set(q.answers.first().copied());
                marks.bad.set(parts::part(id).map(|p| p.id));
            }
        }
        feedback.set(Some(Feedback {
            question: q,
            picked: id.to_string(),
            right,
        }));
    };
    let next = move || {
        let q = session.with_untracked(|s| s.current().cloned());
        marks.clear();
        marks.lit.set(q.as_ref().and_then(|q| q.shown));
        feedback.set(None);
        question.set(q);
    };

    let progress = move || {
        let (left, all) = session.with(|s| (s.remaining(), s.total()));
        view! {
            <div class="pc-quiz-progress">
                <div class="progress"><div class="progress-fill" style:width=format!("{}%", (all - left) * 100 / all.max(1))></div></div>
                <span class="muted small">{format!("{left} {}", t::REMAINING.get(fr))}</span>
            </div>
        }
    };
    let prompt = move || {
        question.get().map(|q| {
            let text = q.prompt.get(fr);
            let ask = |intro: Tr| {
                view! { <p class="pc-prompt"><span class="muted">{intro.get(fr)}</span> " " <strong>{text}</strong></p> }
                    .into_any()
            };
            match kind {
                Kind::Locate(_) => ask(t::CLICK_NAME),
                Kind::Role(_) => ask(t::CLICK_ROLE),
                Kind::Sort(_) => ask(t::SORT_THIS),
                Kind::Cables(_) => view! {
                    <div class="pc-prompt pc-cable">
                        <svg viewBox="0 0 120 80" aria-hidden="true"><g inner_html=plug(q.subject).unwrap_or("")></g></svg>
                        <div><strong>{text}</strong><p class="muted small">{t::PLUG_IN.get(fr)}</p></div>
                    </div>
                }
                .into_any(),
                _ => view! { <p class="pc-prompt"><strong>{text}</strong></p> }.into_any(),
            }
        })
    };
    let choices = move || {
        let q = question.get()?;
        (!q.choices.is_empty()).then(|| {
            let buttons = q
                .choices
                .iter()
                .map(|(id, name)| {
                    let id = *id;
                    let right = q.answers.contains(&id);
                    let picked =
                        move || feedback.with(|f| f.as_ref().is_some_and(|f| f.picked == id));
                    view! {
                        <button class="pc-choice"
                            class:good=move || right && feedback.with(Option::is_some)
                            class:bad=move || !right && picked()
                            disabled=move || feedback.with(Option::is_some)
                            on:click=move |_| answer(id)>{name.get(fr)}</button>
                    }
                })
                .collect_view();
            view! { <div class="pc-choices">{buttons}</div> }
        })
    };
    let outcome = move || {
        feedback.get().map(|f| {
            let q = &f.question;
            let right_name = q
                .answers
                .first()
                .and_then(|a| {
                    q.choices
                        .iter()
                        .find(|c| c.0 == *a)
                        .map(|c| c.1)
                        .or_else(|| parts::part(a).map(|p| p.name))
                })
                .map_or("", |n| n.get(fr));
            let clicked = (!f.right && by_clicking)
                .then(|| parts::part(&f.picked))
                .flatten()
                .map(|p| view! { <p>{t::YOU_CLICKED.get(fr)} " " {p.name.get(fr)}</p> });
            let head = if f.right { t::RIGHT } else { t::WRONG };
            let button = NodeRef::<leptos::html::Button>::new();
            // The keyboard goes on with Enter.
            button.on_load(|b| {
                let _ = b.focus();
            });
            view! {
                <div class="pc-feedback" class:good=f.right class:bad=!f.right>
                    <div role="status">
                        <strong>{if f.right { "✓ " } else { "✗ " }} {head.get(fr)}</strong>
                        {clicked}
                        {(!f.right).then(|| view! { <p>{t::ANSWER_WAS.get(fr)} " " <strong>{right_name}</strong></p> })}
                        <p>{q.why.get(fr)}</p>
                        {(!f.right).then(|| view! { <p class="muted small">{t::COMES_BACK.get(fr)}</p> })}
                    </div>
                    <button class="button" node_ref=button on:click=move |_| next()>{t::NEXT.get(fr)}</button>
                </div>
            }
        })
    };
    let finished = Memo::new(move |_| question.with(Option::is_none));
    let on_pick = Callback::new(move |id: &'static str| {
        if by_clicking {
            answer(id);
        }
    });

    move || {
        if finished.get() {
            view! { <Finished index seed answers=Answers::Picks(picks.get_value()) started shared/> }
                .into_any()
        } else {
            view! {
                {progress}
                <div class="pc-question" class:pc-over=scene.is_some()>
                    <div>{prompt} {choices}</div>
                    {outcome}
                </div>
                {scene.map(|scene| view! {
                    <div class:pc-clickable=by_clicking><SceneView scene marks on_pick named=false fr/></div>
                })}
            }
            .into_any()
        }
    }
}
