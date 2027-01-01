//! Colours HTML and the CSS inside `<style>`. Only for the eyes: it never fails, whatever
//! the code.

/// The kinds of pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tok {
    /// Text and punctuation.
    Plain,
    /// `<div`, `>`.
    Tag,
    /// The name of an attribute or of a property.
    Name,
    /// A string.
    Str,
    /// A number or a colour in CSS.
    Num,
    /// A selector.
    Selector,
    /// A comment.
    Comment,
}

impl Tok {
    /// Its CSS class.
    pub fn class(self) -> &'static str {
        match self {
            Tok::Plain => "",
            Tok::Tag => "web-tag",
            Tok::Name => "web-name",
            Tok::Str => "web-str",
            Tok::Num => "web-num",
            Tok::Selector => "web-sel",
            Tok::Comment => "web-com",
        }
    }
}

/// Where the reader is.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Text,
    /// Inside `<…>`; `true` when a style element is being opened.
    Tag(bool),
    Selector,
    Property,
    Value,
}

/// The coloured pieces of the code, line by line.
pub fn highlight(code: &str) -> Vec<Vec<(Tok, String)>> {
    let mut pieces: Vec<(Tok, &str)> = Vec::new();
    let (mut mode, mut at) = (Mode::Text, 0);
    while at < code.len() {
        let rest = &code[at..];
        let css = matches!(mode, Mode::Selector | Mode::Property | Mode::Value);
        let (tok, len) = if css && rest.starts_with("</") {
            mode = Mode::Tag(false);
            (Tok::Tag, name_len(&rest[2..]) + 2)
        } else if css && rest.starts_with("/*") {
            (Tok::Comment, until(rest, "*/"))
        } else {
            match mode {
                Mode::Text if rest.starts_with("<!--") => (Tok::Comment, until(rest, "-->")),
                Mode::Text if rest.starts_with('<') => {
                    let slash = usize::from(rest[1..].starts_with('/'));
                    let len = 1 + slash + name_len(&rest[1 + slash..]);
                    mode = Mode::Tag(rest[..len].eq_ignore_ascii_case("<style"));
                    (Tok::Tag, len)
                }
                Mode::Text => (Tok::Plain, rest.find('<').unwrap_or(rest.len())),
                Mode::Tag(style) if rest.starts_with('>') => {
                    mode = if style { Mode::Selector } else { Mode::Text };
                    (Tok::Tag, 1)
                }
                _ if rest.starts_with(['"', '\'']) => {
                    let end = rest[1..].find(&rest[..1]).map_or(rest.len(), |i| i + 2);
                    (Tok::Str, end)
                }
                Mode::Tag(_) => match name_len(rest) {
                    0 => (Tok::Plain, char_len(rest)),
                    n => (Tok::Name, n),
                },
                Mode::Selector if rest.starts_with('{') => {
                    mode = Mode::Property;
                    (Tok::Plain, 1)
                }
                Mode::Selector => (Tok::Selector, until_any(rest, "{</\"'")),
                _ if rest.starts_with('}') => {
                    mode = Mode::Selector;
                    (Tok::Plain, 1)
                }
                Mode::Property if rest.starts_with(':') => {
                    mode = Mode::Value;
                    (Tok::Plain, 1)
                }
                Mode::Property => match name_len(rest) {
                    0 => (Tok::Plain, char_len(rest)),
                    n => (Tok::Name, n),
                },
                _ if rest.starts_with(';') => {
                    mode = Mode::Property;
                    (Tok::Plain, 1)
                }
                _ => {
                    let word = name_len(rest.trim_start_matches(['#', '.']));
                    let len = word + rest.len() - rest.trim_start_matches(['#', '.']).len();
                    let number = rest.starts_with('#')
                        || rest[..len]
                            .trim_start_matches(['-', '.'])
                            .starts_with(|c: char| c.is_ascii_digit());
                    match len {
                        0 => (Tok::Plain, char_len(rest)),
                        n => (if number { Tok::Num } else { Tok::Plain }, n),
                    }
                }
            }
        };
        let len = len.max(char_len(rest));
        pieces.push((tok, &rest[..len]));
        at += len;
    }
    let mut lines = vec![Vec::new()];
    for (tok, text) in pieces {
        for (i, part) in text.split('\n').enumerate() {
            if i > 0 {
                lines.push(Vec::new());
            }
            if let (false, Some(line)) = (part.is_empty(), lines.last_mut()) {
                line.push((tok, part.to_string()));
            }
        }
    }
    lines
}

/// Length of the first character.
fn char_len(s: &str) -> usize {
    s.chars().next().map_or(0, char::len_utf8)
}

/// Length of the name at the start of `s`.
fn name_len(s: &str) -> usize {
    s.find(|c: char| !(c.is_alphanumeric() || "-_%.".contains(c)))
        .unwrap_or(s.len())
}

/// Length up to the end of `mark`, or to the end.
fn until(s: &str, mark: &str) -> usize {
    s.find(mark).map_or(s.len(), |i| i + mark.len())
}

/// Length up to one of these characters, at least one character.
fn until_any(s: &str, stops: &str) -> usize {
    let first = char_len(s);
    s[first..]
        .find(|c| stops.contains(c))
        .map_or(s.len(), |i| i + first)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(code: &str) -> Vec<(Tok, String)> {
        highlight(code)
            .into_iter()
            .flatten()
            .filter(|(_, s)| !s.trim().is_empty())
            .collect()
    }

    #[test]
    fn html_and_css_are_coloured() {
        let k = kinds("<p class=\"a\">Hé</p>\n<style>.a { margin: -2px #fff; } /* x */</style>");
        let expect = |t: Tok, s: &str| assert!(k.contains(&(t, s.to_string())), "{s} in {k:?}");
        expect(Tok::Tag, "<p");
        expect(Tok::Name, "class");
        expect(Tok::Str, "\"a\"");
        expect(Tok::Plain, "Hé");
        expect(Tok::Selector, ".a ");
        expect(Tok::Name, "margin");
        expect(Tok::Num, "-2px");
        expect(Tok::Num, "#fff");
        expect(Tok::Comment, "/* x */");
        expect(Tok::Tag, "</style");
    }

    #[test]
    fn nothing_is_lost_or_added() {
        for code in [
            "",
            "\n\n",
            "<",
            "</",
            "<é \"",
            "<style>é{ç:ù;'",
            "<style>/*",
            "<!-- é\n-->a",
            "<style>a{b:..#}</style>x<",
        ] {
            let back: Vec<String> = highlight(code)
                .into_iter()
                .map(|l| l.into_iter().map(|(_, s)| s).collect())
                .collect();
            assert_eq!(back.join("\n"), code);
        }
    }
}
