//! Exercises made of questions.
//!
//! Each question is asked once; after a wrong answer, the right one is shown and the
//! question comes back at the end, until every answer is right. The score counts the
//! questions answered correctly the first time.

use crate::bank::{Cable, Choice, Sorting};
use crate::parts::{PORTS, Scene};
use crate::rng::SplitMix64;
use crate::{Tr, tr};
use std::collections::VecDeque;

/// Questions asked at most in one exercise.
pub const MAX_QUESTIONS: usize = 10;
/// Most answers accepted in one exercise (a question may be missed many times).
pub const MAX_ANSWERS: usize = 300;

/// A question.
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    /// What it is about (see [`crate::subject_name`]).
    pub subject: &'static str,
    /// The text.
    pub prompt: Tr,
    /// The part to highlight on the scene, when the question is "what is this?".
    pub shown: Option<&'static str>,
    /// Ids of the right answers, best first.
    pub answers: Vec<&'static str>,
    /// The possible answers; empty: the student clicks on the scene.
    pub choices: Vec<(&'static str, Tr)>,
    /// Shown after the answer.
    pub why: Tr,
}

/// Ids of multiple-choice answers, in the order of [`Choice::options`].
const OPTION_IDS: [&str; 4] = ["a", "b", "c", "d"];

/// The first `MAX_QUESTIONS` items of a shuffled list.
fn draw<T>(items: &'static [T], rng: &mut SplitMix64) -> Vec<&'static T> {
    let mut all: Vec<&T> = items.iter().collect();
    rng.shuffle(&mut all);
    all.truncate(MAX_QUESTIONS);
    all
}

/// "Where is …?": click on the part.
pub fn locate(scene: &'static Scene, seed: u32) -> Vec<Question> {
    draw(scene.parts, &mut SplitMix64::new(seed))
        .into_iter()
        .map(|p| Question {
            subject: p.id,
            prompt: p.name,
            shown: None,
            answers: vec![p.id],
            choices: Vec::new(),
            why: p.role,
        })
        .collect()
}

/// "What is this?": choose the name of the highlighted part.
pub fn name(scene: &'static Scene, seed: u32) -> Vec<Question> {
    let mut rng = SplitMix64::new(seed);
    draw(scene.parts, &mut rng)
        .into_iter()
        .map(|p| {
            let mut others: Vec<_> = scene.parts.iter().filter(|o| o.id != p.id).collect();
            rng.shuffle(&mut others);
            let mut choices: Vec<_> = others.iter().take(3).map(|o| (o.id, o.name)).collect();
            choices.push((p.id, p.name));
            rng.shuffle(&mut choices);
            Question {
                subject: p.id,
                prompt: tr(
                    "Comment s'appelle l'élément en surbrillance ?",
                    "What is the highlighted element called?",
                ),
                shown: Some(p.id),
                answers: vec![p.id],
                choices,
                why: p.role,
            }
        })
        .collect()
}

/// "What is it for?": click on the part that does this.
pub fn role(scene: &'static Scene, seed: u32) -> Vec<Question> {
    draw(scene.parts, &mut SplitMix64::new(seed))
        .into_iter()
        .map(|p| Question {
            subject: p.id,
            prompt: p.role,
            shown: None,
            answers: vec![p.id],
            choices: Vec::new(),
            why: p.name,
        })
        .collect()
}

/// Sort things into groups.
pub fn sort(s: &'static Sorting, seed: u32) -> Vec<Question> {
    draw(s.items, &mut SplitMix64::new(seed))
        .into_iter()
        .map(|i| Question {
            subject: i.id,
            prompt: i.name,
            shown: None,
            answers: vec![i.bin],
            choices: s.bins.iter().map(|b| (b.id, b.name)).collect(),
            why: i.why,
        })
        .collect()
}

/// Plug cables into the right ports.
pub fn cables(all: &'static [Cable], seed: u32) -> Vec<Question> {
    draw(all, &mut SplitMix64::new(seed))
        .into_iter()
        .map(|c| Question {
            subject: c.id,
            prompt: c.name,
            shown: None,
            answers: c.ports.to_vec(),
            choices: Vec::new(),
            why: c.why,
        })
        .collect()
}

/// Multiple-choice questions.
pub fn choice(all: &'static [Choice], seed: u32) -> Vec<Question> {
    let mut rng = SplitMix64::new(seed);
    draw(all, &mut rng)
        .into_iter()
        .map(|c| {
            let mut choices: Vec<_> = OPTION_IDS.into_iter().zip(c.options).collect();
            rng.shuffle(&mut choices);
            Question {
                subject: c.id,
                prompt: c.question,
                shown: None,
                answers: vec![OPTION_IDS[0]],
                choices,
                why: c.why,
            }
        })
        .collect()
}

/// The scene on which cables are plugged in.
pub fn cable_scene() -> &'static Scene {
    &PORTS
}

/// An exercise in progress.
#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    questions: Vec<Question>,
    queue: VecDeque<usize>,
    missed: Vec<&'static str>,
}

impl Session {
    /// Starts with these questions.
    pub fn new(questions: Vec<Question>) -> Self {
        Self {
            queue: (0..questions.len()).collect(),
            questions,
            missed: Vec::new(),
        }
    }

    /// The question to answer now; `None`: finished.
    pub fn current(&self) -> Option<&Question> {
        self.queue.front().and_then(|i| self.questions.get(*i))
    }

    /// Answers the current question; `true` if right. A missed question comes back later.
    pub fn answer(&mut self, id: &str) -> bool {
        let Some(i) = self.queue.pop_front() else {
            return false;
        };
        let q = &self.questions[i];
        let right = q.answers.contains(&id);
        if !right {
            if !self.missed.contains(&q.subject) {
                self.missed.push(q.subject);
            }
            self.queue.push_back(i);
        }
        right
    }

    /// Number of questions.
    pub fn total(&self) -> usize {
        self.questions.len()
    }

    /// Questions still to answer correctly.
    pub fn remaining(&self) -> usize {
        self.queue.len()
    }

    /// What was missed at least once.
    pub fn missed(&self) -> &[&'static str] {
        &self.missed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::SCENES;

    #[test]
    fn a_missed_question_comes_back_until_answered() {
        let mut s = Session::new(locate(SCENES[0], 1));
        assert_eq!(s.total(), MAX_QUESTIONS);
        let first = s.current().expect("a question").subject;
        assert!(!s.answer("nonsense"));
        assert_eq!(s.remaining(), MAX_QUESTIONS);
        for _ in 1..MAX_QUESTIONS {
            let id = s.current().expect("a question").answers[0];
            assert!(s.answer(id));
        }
        assert_eq!(s.current().expect("the first one again").subject, first);
        assert!(s.answer(first));
        assert!(s.current().is_none());
        assert_eq!(s.missed(), [first]);
        assert!(!s.answer(first), "nothing left to answer");
    }

    #[test]
    fn names_offer_four_different_choices_with_the_right_one() {
        for seed in 0..50 {
            for q in name(SCENES[2], seed) {
                assert_eq!(q.choices.len(), 4);
                assert!(q.choices.iter().any(|c| c.0 == q.subject));
                for (i, c) in q.choices.iter().enumerate() {
                    assert!(q.choices[..i].iter().all(|d| d.0 != c.0));
                }
            }
        }
    }

    #[test]
    fn the_right_choice_is_not_always_in_the_same_place() {
        let places: std::collections::HashSet<usize> = (0..20)
            .flat_map(|s| choice(crate::bank::UNITS, s))
            .filter_map(|q| q.choices.iter().position(|c| c.0 == "a"))
            .collect();
        assert_eq!(places.len(), 4);
    }
}
