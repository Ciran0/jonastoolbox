//! The error type returned by every server function.
//!
//! It crosses the network as JSON, so the browser can show a translated message and react
//! (e.g. go to the login page on [`AppError::Unauthenticated`]).

use jt_core::Lang;
use leptos::server_fn::codec::JsonEncoding;
use leptos::server_fn::error::{FromServerFnError, ServerFnErrorErr};
use serde::{Deserialize, Serialize};

/// What went wrong, safe to show to users.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
pub enum AppError {
    /// Not signed in or session expired.
    #[error("not signed in")]
    Unauthenticated,
    /// Not allowed.
    #[error("forbidden")]
    Forbidden,
    /// Does not exist (or is not visible to this user).
    #[error("not found")]
    NotFound,
    /// Wrong username or password.
    #[error("invalid credentials")]
    InvalidCredentials,
    /// Too many failed logins.
    #[error("too many attempts")]
    TooManyAttempts,
    /// Input refused, with a reason code such as `password_too_short`.
    #[error("invalid input: {0}")]
    Invalid(String),
    /// Server problem, or the request could not be sent / decoded.
    #[error("internal error: {0}")]
    Internal(String),
}

impl FromServerFnError for AppError {
    type Encoder = JsonEncoding;

    fn from_server_fn_error(value: ServerFnErrorErr) -> Self {
        AppError::Internal(value.to_string())
    }
}

impl AppError {
    /// A message for users, in their language.
    pub fn message(&self, lang: Lang) -> String {
        let fr = lang == Lang::Fr;
        let s = match self {
            AppError::Unauthenticated => {
                if fr {
                    "Ta session a expiré. Reconnecte-toi."
                } else {
                    "Your session has expired. Please sign in again."
                }
            }
            AppError::Forbidden => {
                if fr {
                    "Tu n'as pas accès à cette page."
                } else {
                    "You don't have access to this page."
                }
            }
            AppError::NotFound => {
                if fr {
                    "Introuvable."
                } else {
                    "Not found."
                }
            }
            AppError::InvalidCredentials => {
                if fr {
                    "Nom d'utilisateur ou mot de passe incorrect."
                } else {
                    "Wrong username or password."
                }
            }
            AppError::TooManyAttempts => {
                if fr {
                    "Trop d'essais. Réessaie dans quelques minutes."
                } else {
                    "Too many attempts. Try again in a few minutes."
                }
            }
            AppError::Invalid(code) => return invalid_message(code, lang),
            AppError::Internal(_) => {
                if fr {
                    "Un problème est survenu. Réessaie plus tard."
                } else {
                    "Something went wrong. Please try again later."
                }
            }
        };
        s.to_string()
    }
}

/// Translates the reason codes used by `jt-services`.
fn invalid_message(code: &str, lang: Lang) -> String {
    let (fr, en) = match code {
        "password_too_short" => (
            "Le mot de passe doit contenir au moins 8 caractères.",
            "The password must be at least 8 characters long.",
        ),
        "password_too_long" => (
            "Ce mot de passe est trop long.",
            "This password is too long.",
        ),
        "password_too_common" => (
            "Ce mot de passe est trop facile à deviner.",
            "This password is too easy to guess.",
        ),
        "password_equals_username" => (
            "Le mot de passe ne peut pas être ton nom d'utilisateur.",
            "The password cannot be your username.",
        ),
        "password_unchanged" => (
            "Choisis un mot de passe différent de l'ancien.",
            "Choose a password different from the old one.",
        ),
        "password_mismatch" => (
            "Les deux mots de passe ne correspondent pas.",
            "The two passwords do not match.",
        ),
        "invalid_class_name" => (
            "Nom de classe invalide (1 à 80 caractères).",
            "Invalid class name (1 to 80 characters).",
        ),
        "invalid_school_year" => (
            "Année scolaire invalide (ex. 2026-2027).",
            "Invalid school year (e.g. 2026-2027).",
        ),
        "no_names" => ("Entre au moins un nom.", "Enter at least one name."),
        "too_many_names" => (
            "Trop de noms en une fois (60 maximum).",
            "Too many names at once (60 maximum).",
        ),
        "invalid_name" => ("Nom invalide.", "Invalid name."),
        "unknown_tool" => ("Outil inconnu.", "Unknown tool."),
        "code_too_long" => ("Ce code est trop long.", "This code is too long."),
        "still_busy" => (
            "Ton envoi précédent est encore en cours de correction.",
            "Your previous submission is still being checked.",
        ),
        "storage_full" => (
            "Tu as enregistré trop de travail dans cet outil. Préviens ton professeur.",
            "You have saved too much work in this tool. Tell your teacher.",
        ),
        "already_exists" => ("Cela existe déjà.", "This already exists."),
        _ => ("Données invalides.", "Invalid data."),
    };
    (if lang == Lang::Fr { fr } else { en }).to_string()
}

#[cfg(feature = "ssr")]
impl From<jt_services::ServiceError> for AppError {
    fn from(e: jt_services::ServiceError) -> Self {
        use jt_services::ServiceError as S;
        match e {
            S::Unauthenticated => AppError::Unauthenticated,
            S::Forbidden => AppError::Forbidden,
            S::NotFound => AppError::NotFound,
            S::InvalidCredentials => AppError::InvalidCredentials,
            S::TooManyAttempts => AppError::TooManyAttempts,
            S::Invalid(code) => AppError::Invalid(code),
            S::Internal => AppError::Internal(String::new()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_has_a_message_in_both_languages() {
        let all = [
            AppError::Unauthenticated,
            AppError::Forbidden,
            AppError::NotFound,
            AppError::InvalidCredentials,
            AppError::TooManyAttempts,
            AppError::Invalid("password_too_short".into()),
            AppError::Invalid("???".into()),
            AppError::Internal("x".into()),
        ];
        for e in all {
            assert!(!e.message(Lang::Fr).is_empty());
            assert_ne!(e.message(Lang::Fr), e.message(Lang::En), "{e:?}");
        }
    }
}
