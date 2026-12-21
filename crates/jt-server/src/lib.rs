//! The JonasToolbox server: configuration, HTTP router and CLI commands.
//!
//! The binary (`main.rs`) parses the command line and calls into this library, so the
//! router can be exercised by integration tests (`tests/http.rs`).

pub mod config;
pub mod routes;

pub use config::Config;
pub use routes::build_router;
