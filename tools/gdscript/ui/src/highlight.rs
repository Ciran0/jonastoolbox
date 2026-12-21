//! Syntax colouring for the editor and the examples: splits one line of GDScript into
//! coloured pieces. It is deliberately forgiving (unfinished strings are fine): it runs on
//! every key press, on code that is often incomplete.

/// The colour class of a piece of code (CSS class `gd-<name>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    /// Anything else (operators, spaces, names).
    Plain,
    /// A keyword such as `func` or `if`.
    Keyword,
    /// A string literal.
    Str,
    /// A number.
    Number,
    /// A comment.
    Comment,
    /// A name followed by `(`: a function call or definition.
    Call,
    /// A built-in type name such as `int` or `Vector2`.
    Type,
}

impl Token {
    /// The CSS class.
    pub fn class(self) -> &'static str {
        match self {
            Token::Plain => "",
            Token::Keyword => "gd-kw",
            Token::Str => "gd-str",
            Token::Number => "gd-num",
            Token::Comment => "gd-com",
            Token::Call => "gd-call",
            Token::Type => "gd-type",
        }
    }
}

const KEYWORDS: &[&str] = &[
    "var",
    "const",
    "func",
    "return",
    "if",
    "elif",
    "else",
    "for",
    "in",
    "while",
    "match",
    "break",
    "continue",
    "pass",
    "and",
    "or",
    "not",
    "true",
    "false",
    "null",
    "extends",
    "class_name",
    "is",
    "self",
    "signal",
    "enum",
    "static",
];

const TYPES: &[&str] = &[
    "int",
    "float",
    "bool",
    "String",
    "Array",
    "Dictionary",
    "Vector2",
    "void",
    "Node",
    "Node2D",
];

/// The coloured pieces of `line`; joined together they give `line` back.
pub fn highlight(line: &str) -> Vec<(Token, String)> {
    let chars: Vec<char> = line.chars().collect();
    let mut out: Vec<(Token, String)> = Vec::new();
    let mut push = |tok: Token, text: String| match out.last_mut() {
        Some((last, s)) if *last == tok && tok == Token::Plain => s.push_str(&text),
        _ => out.push((tok, text)),
    };
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        if c == '#' {
            push(Token::Comment, chars[i..].iter().collect());
            break;
        } else if c == '"' || c == '\'' {
            i += 1;
            while i < chars.len() && chars[i] != c {
                if chars[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(chars.len());
            push(Token::Str, chars[start..i].iter().collect());
        } else if c.is_ascii_digit() {
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '.' || chars[i] == '_')
            {
                i += 1;
            }
            push(Token::Number, chars[start..i].iter().collect());
        } else if c.is_alphabetic() || c == '_' {
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let tok = if KEYWORDS.contains(&word.as_str()) {
                Token::Keyword
            } else if TYPES.contains(&word.as_str()) {
                Token::Type
            } else if chars.get(i) == Some(&'(') {
                Token::Call
            } else {
                Token::Plain
            };
            push(tok, word);
        } else {
            i += 1;
            push(Token::Plain, c.to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_join_back_and_are_classified() {
        let line = "\tvar hp: int = max(3, 4.5) # \"note\"";
        let pieces = highlight(line);
        let joined: String = pieces.iter().map(|(_, s)| s.as_str()).collect();
        assert_eq!(joined, line);
        let kinds: Vec<Token> = pieces
            .iter()
            .map(|(t, _)| *t)
            .filter(|t| *t != Token::Plain)
            .collect();
        assert_eq!(
            kinds,
            [
                Token::Keyword,
                Token::Type,
                Token::Call,
                Token::Number,
                Token::Number,
                Token::Comment
            ]
        );
        // Unfinished strings and escapes do not panic.
        assert_eq!(highlight("print(\"oops")[2].0, Token::Str);
        assert_eq!(highlight("\"a\\\"b\"").len(), 1);
        assert_eq!(highlight("é = 'ça'").len(), 2);
    }
}
