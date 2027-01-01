//! Engine of **Dactylo**, the touch-typing tutor: pure Rust, no UI, no database.
//!
//! - [`layout`]: the Belgian AZERTY keyboard — which key and which finger produce each
//!   character, including Shift, AltGr and dead keys (`^` then `e` gives `ê`);
//! - [`session`]: a typing session over a target text, fed one keystroke at a time, and its
//!   [`session::Stats`] (WPM, accuracy, mistakes per character); [`session::replay`]
//!   lets the server recompute the stats from the keystroke log instead of trusting the
//!   browser;
//! - [`lessons`]: the course — units of lessons that introduce a few keys at a time, then
//!   words, sentences and texts — and the star rating of an attempt.
//! - [`speed`]: the speed test (time, words or quotation), where mistakes do not stop the
//!   student, and [`speed::grade`] for the server; its texts are in [`words`].
//!
//! The same code runs in the browser (live feedback) and on the server (validation).

pub mod layout;
pub mod lessons;
pub mod session;
pub mod speed;
pub mod words;

pub use layout::{BELGIAN_AZERTY, Finger, Hand, KeyDef, KeyKind, Layout, Stroke};
pub use lessons::{LESSONS, Lesson, LessonKind, UNITS, Unit, lesson, lesson_index, stars};
pub use session::{Keystroke, Outcome, ReplayError, Session, Stats, replay};
pub use speed::{Mode, QuoteLength, SpeedStats, SpeedTest};
