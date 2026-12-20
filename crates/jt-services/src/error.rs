//! Errors returned by the services, designed to be shown to users safely.

use jt_db::DbError;
use serde::{Deserialize, Serialize};

/// What went wrong, in terms the UI can translate. Internal details are logged, not sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
pub enum ServiceError {
    /// Not signed in (or the session expired).
    #[error("not signed in")]
    Unauthenticated,
    /// Signed in, but not allowed to do this.
    #[error("forbidden")]
    Forbidden,
    /// The thing does not exist (or the user may not know it exists).
    #[error("not found")]
    NotFound,
    /// Wrong username or password (deliberately not saying which).
    #[error("invalid credentials")]
    InvalidCredentials,
    /// Too many failed logins; try again later.
    #[error("too many attempts")]
    TooManyAttempts,
    /// The input was refused; the code says why (e.g. `"password_too_short"`).
    #[error("invalid input: {0}")]
    Invalid(String),
    /// Something broke on the server; details are in the logs.
    #[error("internal error")]
    Internal,
}

/// Result type of the services.
pub type ServiceResult<T> = Result<T, ServiceError>;

impl From<DbError> for ServiceError {
    fn from(e: DbError) -> Self {
        match e {
            DbError::NotFound => ServiceError::NotFound,
            DbError::Conflict => ServiceError::Invalid("already_exists".into()),
            other => {
                tracing::error!(error = %other, "database error");
                ServiceError::Internal
            }
        }
    }
}

/// Shorthand for refusing invalid input with a reason code.
pub(crate) fn invalid<T>(code: &str) -> ServiceResult<T> {
    Err(ServiceError::Invalid(code.to_string()))
}
