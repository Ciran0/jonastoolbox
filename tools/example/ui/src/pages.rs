//! Leptos components of the example tool.

use crate::MANIFEST;
use crate::api::{new_quiz, submit_quiz};
use jt_example_engine::{Question, generate_quiz};
use jt_tool_api::ui::ErrorBox;
use jt_tool_api::{Lang, use_lang};
use leptos::prelude::*;

/// Texts of this tool, one `const` per language.
struct Texts {
    intro: &'static str,
    start: &'static str,
    answer: &'static str,
    saving: &'static str,
    score: &'static str,
    again: &'static str,
}

const FR: Texts = Texts {
    intro: "Résous dix calculs de tête. Appuie sur Entrée pour valider chaque réponse.",
    start: "Commencer",
    answer: "Valider",
    saving: "Enregistrement…",
    score: "Ton score :",
    again: "Recommencer",
};

const EN: Texts = Texts {
    intro: "Solve ten sums in your head. Press Enter to submit each answer.",
    start: "Start",
    answer: "Submit",
    saving: "Saving…",
    score: "Your score:",
    again: "Play again",
};

fn texts(lang: Lang) -> &'static Texts {
    match lang {
        Lang::Fr => &FR,
        Lang::En => &EN,
    }
}

/// The quiz page: start, answer ten questions, see the score saved by the server.
#[component]
pub fn QuizPage() -> impl IntoView {
    let lang = use_lang();
    let t = texts(lang);

    let seed = RwSignal::new(None::<u64>);
    let questions = RwSignal::new(Vec::<Question>::new());
    let answers = RwSignal::new(Vec::<Option<u32>>::new());
    let input = RwSignal::new(String::new());
    let result = RwSignal::new(None::<u32>);
    let error = RwSignal::new(None::<String>);

    let start = Action::new(move |_: &()| async move {
        match new_quiz().await {
            Ok(s) => {
                seed.set(Some(s));
                questions.set(generate_quiz(s));
                answers.set(Vec::new());
                result.set(None);
                error.set(None);
            }
            Err(e) => error.set(Some(e.message(lang))),
        }
    });

    let finish = Action::new(move |payload: &(u64, Vec<Option<u32>>)| {
        let (s, a) = payload.clone();
        async move {
            match submit_quiz(s, a).await {
                Ok(correct) => result.set(Some(correct)),
                Err(e) => error.set(Some(e.message(lang))),
            }
        }
    });

    let on_answer = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let value = input.get().trim().parse::<u32>().ok();
        input.set(String::new());
        answers.update(|a| a.push(value));
        if answers.with(Vec::len) == questions.with(Vec::len)
            && let Some(s) = seed.get() {
                finish.dispatch((s, answers.get()));
            }
    };

    let body = move || {
        let total = questions.with(Vec::len);
        let done = answers.with(Vec::len);
        if let Some(correct) = result.get() {
            view! {
                <p class="quiz-result">{format!("{} {correct}/{total}", t.score)}</p>
                <button class="button" on:click=move |_| { start.dispatch(()); }>{t.again}</button>
            }
            .into_any()
        } else if total == 0 {
            view! {
                <p>{t.intro}</p>
                <button class="button" on:click=move |_| { start.dispatch(()); }>{t.start}</button>
            }
            .into_any()
        } else if done < total {
            let question = questions.with(|q| q[done]);
            view! {
                <form class="quiz-form" on:submit=on_answer>
                    <p class="quiz-progress">{format!("{}/{total}", done + 1)}</p>
                    <label class="quiz-question">
                        {format!("{} = ", question.text())}
                        <input type="text" inputmode="numeric" autocomplete="off" autofocus bind:value=input/>
                    </label>
                    <button class="button" type="submit">{t.answer}</button>
                </form>
            }
            .into_any()
        } else {
            view! { <p>{t.saving}</p> }.into_any()
        }
    };

    view! {
        <div class="tool tool-example">
            <h1>{MANIFEST.icon} " " {MANIFEST.name.get(lang)}</h1>
            <ErrorBox message=Signal::derive(move || error.get())/>
            {body}
        </div>
    }
}
