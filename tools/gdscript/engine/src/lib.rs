//! Engine of the GDScript tutorial: a GDScript interpreter and the course.
//!
//! The interpreter covers the subset of GDScript 4 a beginner meets: variables (typed or
//! not), constants, functions with defaults and return types, `if`/`elif`/`else`,
//! `while`, `for`, `match`, arrays, dictionaries, `Vector2`, strings and the usual
//! built-in functions. It runs in the browser (WebAssembly, instant feedback) and on the
//! server (re-checking a submitted exercise), so it is pure and deterministic: no clock,
//! seeded random numbers, a step budget against endless loops and a memory limit ([`meter`]).
//!
//! Pipeline: [`lexer`] → [`parser`] (AST in [`ast`]) → [`analyze`] (static checks with
//! friendly messages) → [`interp`] (running), with [`turtle`] as a drawing host.
//! [`checks`] runs a program against an [`course::Exercise`]; [`course`] holds the lessons.
//!
//! Errors ([`error::Diagnostic`]) carry a line and a bilingual, beginner-friendly message.

pub mod analyze;
pub mod ast;
pub mod builtins;
pub mod checks;
pub mod course;
pub mod error;
pub mod interp;
pub mod lexer;
pub mod meter;
pub mod parser;
pub mod turtle;
pub mod value;

pub use checks::{CheckOutcome, Report, check_exercise, run_program};
pub use course::{Check, Exercise, LESSONS, Lesson, Tr};
pub use error::Diagnostic;
