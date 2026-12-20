//! Domain types and rules of JonasToolbox.
//!
//! This crate is pure: no database, no network, no UI framework. It holds the vocabulary
//! shared by every other crate (users, roles, classes, tools, languages) and the rules that
//! decide who may do what. Keeping the rules here makes them cheap to unit-test.
//!
//! See `docs/src/architecture.md` for where this crate sits.

pub mod activity;
pub mod class;
pub mod environment;
pub mod ids;
pub mod lang;
pub mod names;
pub mod password;
pub mod permissions;
pub mod throttle;
pub mod user;

pub use activity::{ActivityRecord, NewActivity};
pub use class::{ClassInfo, ClassSummary};
pub use environment::Environment;
pub use ids::{ClassId, ToolId, UserId};
pub use lang::Lang;
pub use user::{Role, User};
