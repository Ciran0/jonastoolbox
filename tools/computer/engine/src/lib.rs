//! Engine of the "Anatomy of a computer" tool: what there is to learn, the exercises, and
//! a small simulated Windows desktop.
//!
//! - [`parts`]: the five illustrated scenes and their elements (names, roles, tips);
//! - [`quiz`]: exercises made of questions, repeated until every answer is right;
//! - [`bank`]: the material of the sorting, cabling and multiple-choice exercises;
//! - [`assembly`]: building a PC, component by component;
//! - [`desktop`]: the simulated desktop (files, windows, recycle bin, notepad);
//! - [`missions`]: tasks to carry out on that desktop;
//! - [`activities`]: the course: every exercise in order, and its grading.
//!
//! Grading replays the student's answers, in the browser (live feedback) and on the server
//! (the result that is saved), so everything here is pure and deterministic.

pub mod activities;
pub mod assembly;
pub mod bank;
pub mod desktop;
pub mod missions;
pub mod parts;
pub mod quiz;
pub mod rng;

pub use activities::{ACTIVITIES, Activity, Answers, Chapter, Grade, Kind, activity, grade};
pub use parts::{Part, SCENES, Scene};

/// A text in both languages of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tr {
    /// French.
    pub fr: &'static str,
    /// English.
    pub en: &'static str,
}

impl Tr {
    /// The text in French (`true`) or English.
    pub fn get(&self, fr: bool) -> &'static str {
        if fr { self.fr } else { self.en }
    }
}

/// Shorthand for a [`Tr`].
pub const fn tr(fr: &'static str, en: &'static str) -> Tr {
    Tr { fr, en }
}

/// The name of anything a question can be about (a part, a file type, a cable…), for the
/// teacher's statistics.
pub fn subject_name(id: &str) -> Option<Tr> {
    parts::part(id)
        .map(|p| p.name)
        .or_else(|| bank::subject_name(id))
}
