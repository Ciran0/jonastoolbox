//! Server-side use cases of JonasToolbox.
//!
//! Each public function is one thing a user can do ("log in", "add students to a class",
//! "enable a tool"). It loads data through `jt-db`, asks `jt-core::permissions` whether the
//! acting user may do it, then writes. Nothing here knows about HTTP or Leptos, so the whole
//! permission matrix is tested with plain async tests (see `tests/`).
//!
//! The Leptos server functions in `jt-app` and the tools are thin wrappers around this crate.

pub mod auth;
pub mod classes;
pub mod demo;
pub mod error;
pub mod state;
pub mod students;
pub mod tools;

pub use error::{ServiceError, ServiceResult};
pub use state::{AppState, Environment};

/// Current time as unix seconds.
pub fn now_unix() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}
