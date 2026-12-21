//! Engine of the **working-memory trainer**: pure Rust, no UI, no database, no clock.
//!
//! The games reproduce the tasks used in working-memory research and training programmes
//! (see `docs/src/tools/memory.md` for the references):
//!
//! | Game | Paradigm | Level = |
//! |---|---|---|
//! | [`GameId::Digits`] / [`GameId::DigitsBackward`] | digit span (Wechsler; Cogmed) | sequence length |
//! | [`GameId::Corsi`] / [`GameId::CorsiBackward`] | Corsi block-tapping (Corsi, 1972) | sequence length |
//! | [`GameId::Matrix`] | visual patterns (Della Sala et al., 1999) | cells to remember |
//! | [`GameId::NBack`] / [`GameId::DualNBack`] | (dual) n-back (Jaeggi et al., 2008) | *n* |
//! | [`GameId::OperationSpan`] | complex span (Unsworth et al., 2005) | set size |
//!
//! Every game is **adaptive**: the level follows the student's answers (see [`staircase`]),
//! so each student trains at the edge of their own capacity.
//!
//! Modules:
//!
//! - [`games`]: the list of games, their level ranges and timings;
//! - [`trials`]: generation of a trial from a seed, and grading of an answer;
//! - [`staircase`]: the rules that raise or lower the level;
//! - [`session`]: a play session; [`session::replay`] lets the server recompute a session
//!   from the seed and the answers instead of trusting the browser's score;
//! - [`settings`]: the per-class settings chosen by the teacher;
//! - [`rng`]: a random generator that gives identical numbers in the browser and on the
//!   server.

pub mod games;
pub mod rng;
pub mod session;
pub mod settings;
pub mod staircase;
pub mod trials;

pub use games::{CORSI_BLOCKS, GameId, NBACK_LETTERS, OSPAN_LETTERS};
pub use rng::SplitMix64;
pub use session::{ReplayError, Session, SessionResult, replay, start_level};
pub use settings::{MemorySettings, Speed, Timings};
pub use trials::{Answer, Equation, NBackBlock, OspanItem, Trial, TrialResult};
