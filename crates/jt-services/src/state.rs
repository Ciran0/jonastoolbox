//! Shared server state handed to every service call.

pub use jt_core::Environment;
use jt_core::throttle::{Limit, LoginThrottle};
use jt_db::Db;
use std::sync::{Arc, Mutex};

/// Everything services need: database, throttles and settings. Cheap to clone.
#[derive(Debug, Clone)]
pub struct AppState {
    /// Database handle.
    pub db: Db,
    /// Which deployment this is.
    pub environment: Environment,
    /// How long a login session lasts, in seconds.
    pub session_ttl_secs: i64,
    /// Whether session cookies get the `Secure` flag (true behind HTTPS).
    pub secure_cookies: bool,
    /// Failed logins per username.
    pub(crate) user_throttle: Arc<Mutex<LoginThrottle>>,
    /// Failed logins per client address.
    pub(crate) client_throttle: Arc<Mutex<LoginThrottle>>,
}

impl AppState {
    /// Creates the state with the default login limits
    /// (5 failures per username / 100 per address in 15 minutes).
    pub fn new(
        db: Db,
        environment: Environment,
        session_ttl_secs: i64,
        secure_cookies: bool,
    ) -> Self {
        Self {
            db,
            environment,
            session_ttl_secs,
            secure_cookies,
            user_throttle: Arc::new(Mutex::new(LoginThrottle::new(Limit {
                max_failures: 5,
                window_secs: 15 * 60,
            }))),
            client_throttle: Arc::new(Mutex::new(LoginThrottle::new(Limit {
                // A whole school shares one address: leave room for a class mistyping its
                // first passwords. The limit per username is what stops guessing.
                max_failures: 100,
                window_secs: 15 * 60,
            }))),
        }
    }

    /// A state over a fresh in-memory database, for tests.
    pub async fn for_tests() -> Self {
        let db = Db::in_memory()
            .await
            .unwrap_or_else(|e| panic!("in-memory db: {e}"));
        Self::new(db, Environment::Local, 3600, false)
    }
}
