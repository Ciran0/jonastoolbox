//! Language helpers shared by the shell and the tools.
//!
//! The shell provides the current [`Lang`] as a Leptos context at the root of the app;
//! [`use_lang`] reads it. Texts are plain Rust values, so a missing translation is a
//! compile error. Larger UIs define a struct of `&'static str` fields with one `const`
//! per language (see `jt-app/src/i18n.rs`); a few strings can use [`Text`].

use jt_core::Lang;

/// The current UI language (French if the shell did not provide one).
pub fn use_lang() -> Lang {
    leptos::prelude::use_context::<Lang>().unwrap_or_default()
}

/// A string in every supported language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Text {
    /// French.
    pub fr: &'static str,
    /// English.
    pub en: &'static str,
}

impl Text {
    /// The string in `lang`.
    pub fn get(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Fr => self.fr,
            Lang::En => self.en,
        }
    }
}

/// Builds a [`Text`]: `text!("Bonjour", "Hello")`.
#[macro_export]
macro_rules! text {
    ($fr:expr, $en:expr $(,)?) => {
        $crate::Text { fr: $fr, en: $en }
    };
}

/// Formats a unix timestamp as a Belgian date (`20/12/2026`), in Belgian winter time.
pub fn format_date(unix: i64) -> String {
    let offset = time::UtcOffset::from_hms(1, 0, 0).unwrap_or(time::UtcOffset::UTC);
    match time::OffsetDateTime::from_unix_timestamp(unix) {
        Ok(t) => {
            let t = t.to_offset(offset);
            format!("{:02}/{:02}/{}", t.day(), u8::from(t.month()), t.year())
        }
        Err(_) => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_dates() {
        assert_eq!(format_date(1_798_761_600), "01/01/2027"); // 2027-01-01T00:00Z
        assert_eq!(format_date(1_798_758_000), "01/01/2027"); // 23:00Z the day before = 00:00 in Brussels
    }

    #[test]
    fn text_picks_the_language() {
        let t = text!("Bonjour", "Hello");
        assert_eq!(t.get(Lang::Fr), "Bonjour");
        assert_eq!(t.get(Lang::En), "Hello");
    }
}
