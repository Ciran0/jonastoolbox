//! Engine of the logic-circuit simulator: parts, circuits, simulation, levels and their
//! automatic checks. Pure logic, no UI, no database.
//!
//! - [`part`]: the kinds of parts (NAND, adders, latches…) and what they compute;
//! - [`circuit`]: a design — placed parts and wires — with validation and edits;
//! - [`sim`]: the simulator (one delay per part, loops allowed, oscillation detected);
//! - [`geometry`]: where parts, pins and wires are on the board, and what is under a point;
//! - [`netlist`]: circuits written as short texts, and automatic placement;
//! - [`levels`]: the course; [`check`]: grading a design against a level.

pub mod check;
pub mod circuit;
pub mod geometry;
pub mod levels;
pub mod netlist;
pub mod part;
pub mod sim;

pub use check::{Report, Row, check_level};
pub use circuit::{Circuit, CircuitError, Component, Pin, Wire};
pub use levels::{Chapter, LEVELS, Level, Tr};
pub use part::PartKind;
pub use sim::Sim;
