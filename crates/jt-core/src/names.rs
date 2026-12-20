//! Display names and usernames for student accounts.
//!
//! Privacy rule (see `docs/src/security-privacy.md`): only a first name and an initial are
//! stored. The teacher may type full names; they are shortened before being saved.

/// Shortens a typed name to "first name(s) + initial of the last word".
///
/// `"Léa Dupont"` → `"Léa D."`, `"Jean-Pierre Martin"` → `"Jean-Pierre M."`,
/// `"Léa"` → `"Léa"`. Extra whitespace is ignored. Returns `None` for an empty name.
pub fn display_name_from_input(input: &str) -> Option<String> {
    let words: Vec<&str> = input.split_whitespace().collect();
    match words.as_slice() {
        [] => None,
        [single] => Some((*single).to_string()),
        [first @ .., last] => {
            let initial = last.chars().find(|c| c.is_alphabetic())?;
            Some(format!("{} {}.", first.join(" "), initial.to_uppercase()))
        }
    }
}

/// Builds the base username for a display name: `"Léa D."` → `"lea.d"`.
///
/// Accents are removed and only `a-z`, `0-9` and a single `.` separator are kept, so it
/// is easy to type on any keyboard. Returns `"eleve"` if nothing usable is left.
pub fn base_username(display_name: &str) -> String {
    let words: Vec<String> = display_name
        .split_whitespace()
        .map(|w| {
            w.chars()
                .flat_map(fold_char)
                .filter(|c| c.is_ascii_alphanumeric())
                .collect::<String>()
        })
        .filter(|w| !w.is_empty())
        .collect();
    let base = match words.as_slice() {
        [] => String::new(),
        [single] => single.clone(),
        [first @ .., last] => format!("{}.{}", first.join(""), last),
    };
    if base.is_empty() {
        "eleve".to_string()
    } else {
        base
    }
}

/// Picks a free username: the base itself, or the base followed by the smallest
/// number ≥ 2 that is not taken.
pub fn unique_username(base: &str, is_taken: impl Fn(&str) -> bool) -> String {
    if !is_taken(base) {
        return base.to_string();
    }
    (2u32..)
        .map(|n| format!("{base}{n}"))
        .find(|candidate| !is_taken(candidate))
        .unwrap_or_else(|| base.to_string()) // unreachable: the range is unbounded
}

/// Lowercases and removes diacritics from common Latin letters (enough for Belgian names).
fn fold_char(c: char) -> impl Iterator<Item = char> {
    let folded: &str = match c.to_lowercase().next().unwrap_or(c) {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => "a",
        'ç' => "c",
        'è' | 'é' | 'ê' | 'ë' => "e",
        'ì' | 'í' | 'î' | 'ï' => "i",
        'ñ' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => "o",
        'ù' | 'ú' | 'û' | 'ü' => "u",
        'ý' | 'ÿ' => "y",
        'æ' => "ae",
        'œ' => "oe",
        'ß' => "ss",
        other => return OneOrStr::One(Some(other)),
    };
    OneOrStr::Str(folded.chars())
}

/// Small iterator that yields either one char or the chars of a static string.
enum OneOrStr {
    One(Option<char>),
    Str(std::str::Chars<'static>),
}

impl Iterator for OneOrStr {
    type Item = char;
    fn next(&mut self) -> Option<char> {
        match self {
            OneOrStr::One(c) => c.take(),
            OneOrStr::Str(chars) => chars.next(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_full_names() {
        assert_eq!(
            display_name_from_input("Léa Dupont").as_deref(),
            Some("Léa D.")
        );
        assert_eq!(
            display_name_from_input("  Jean-Pierre   martin ").as_deref(),
            Some("Jean-Pierre M.")
        );
        assert_eq!(
            display_name_from_input("Anne Marie Van Damme").as_deref(),
            Some("Anne Marie Van D.")
        );
        assert_eq!(display_name_from_input("Léa D.").as_deref(), Some("Léa D."));
        assert_eq!(display_name_from_input("Léa").as_deref(), Some("Léa"));
        assert_eq!(display_name_from_input("   "), None);
    }

    #[test]
    fn builds_ascii_usernames() {
        assert_eq!(base_username("Léa D."), "lea.d");
        assert_eq!(base_username("Jean-Pierre M."), "jeanpierre.m");
        assert_eq!(base_username("Chloé"), "chloe");
        assert_eq!(base_username("Œdipe Ç."), "oedipe.c");
        assert_eq!(base_username("李"), "eleve");
    }

    #[test]
    fn adds_a_number_on_collision() {
        let taken = ["lea.d", "lea.d2"];
        assert_eq!(unique_username("lea.d", |u| taken.contains(&u)), "lea.d3");
        assert_eq!(unique_username("tom.b", |u| taken.contains(&u)), "tom.b");
    }

    proptest::proptest! {
        #[test]
        fn usernames_are_always_typable(name in "\\PC{0,40}") {
            let username = base_username(&name);
            proptest::prop_assert!(!username.is_empty());
            proptest::prop_assert!(username.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.'));
        }
    }
}
