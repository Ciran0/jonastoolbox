//! User interface languages.
//!
//! The UI is in French by default and can be switched to English. The choice is stored
//! in the `jt_lang` cookie so it also applies before login.

use serde::{Deserialize, Serialize};

/// Name of the cookie holding the chosen language.
pub const LANG_COOKIE: &str = "jt_lang";

/// A supported UI language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Lang {
    /// French (default).
    #[default]
    Fr,
    /// English.
    En,
}

impl Lang {
    /// All supported languages, in menu order.
    pub const ALL: [Lang; 2] = [Lang::Fr, Lang::En];

    /// BCP 47 code, used in `<html lang>` and in the cookie.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
        }
    }

    /// Parses a language code; unknown codes give `None`.
    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "fr" => Some(Lang::Fr),
            "en" => Some(Lang::En),
            _ => None,
        }
    }

    /// Finds the language in a raw `Cookie` header, falling back to the default.
    pub fn from_cookie_header(header: Option<&str>) -> Self {
        header
            .into_iter()
            .flat_map(|h| h.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(name, _)| *name == LANG_COOKIE)
            .and_then(|(_, value)| Lang::from_code(value))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_language_from_cookie_header() {
        assert_eq!(
            Lang::from_cookie_header(Some("a=1; jt_lang=en; b=2")),
            Lang::En
        );
        assert_eq!(Lang::from_cookie_header(Some("jt_lang=fr")), Lang::Fr);
    }

    #[test]
    fn defaults_to_french() {
        assert_eq!(Lang::from_cookie_header(None), Lang::Fr);
        assert_eq!(Lang::from_cookie_header(Some("jt_lang=de")), Lang::Fr);
        assert_eq!(Lang::from_cookie_header(Some("other=en")), Lang::Fr);
    }

    #[test]
    fn codes_round_trip() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
        }
    }
}
