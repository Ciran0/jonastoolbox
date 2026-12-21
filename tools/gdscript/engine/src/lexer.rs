//! The lexer: source text → tokens, with indentation turned into `Indent` / `Dedent`
//! tokens like Python, and a [`Span`] on every token for error messages.
//!
//! Rules followed from GDScript:
//! - a block's lines must all use the same indentation, and one line may not mix tabs and
//!   spaces in its indentation;
//! - newlines inside `()`, `[]`, `{}` and after a trailing `\` do not end a statement;
//! - `#` starts a comment until the end of the line; blank and comment lines are ignored.

use crate::error::{Diagnostic, ErrorKind};
use serde::{Deserialize, Serialize};

/// A position in the source: byte range, and the 1-based line and column of its start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Span {
    /// Byte offset of the first character.
    pub start: u32,
    /// Byte offset just past the last character.
    pub end: u32,
    /// Line number, from 1.
    pub line: u32,
    /// Column (in characters), from 1.
    pub col: u32,
}

impl Span {
    /// A span covering `self` and `other` (which must come later in the source).
    pub fn to(self, other: Span) -> Span {
        Span {
            end: other.end.max(self.end),
            ..self
        }
    }
}

/// The keywords of the language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)] // the names are the keywords
pub enum Kw {
    Var,
    Const,
    Func,
    Return,
    If,
    Elif,
    Else,
    For,
    In,
    While,
    Match,
    Break,
    Continue,
    Pass,
    And,
    Or,
    Not,
    True,
    False,
    Null,
    Extends,
    ClassName,
    Is,
}

impl Kw {
    fn parse(word: &str) -> Option<Kw> {
        Some(match word {
            "var" => Kw::Var,
            "const" => Kw::Const,
            "func" => Kw::Func,
            "return" => Kw::Return,
            "if" => Kw::If,
            "elif" => Kw::Elif,
            "else" => Kw::Else,
            "for" => Kw::For,
            "in" => Kw::In,
            "while" => Kw::While,
            "match" => Kw::Match,
            "break" => Kw::Break,
            "continue" => Kw::Continue,
            "pass" => Kw::Pass,
            "and" => Kw::And,
            "or" => Kw::Or,
            "not" => Kw::Not,
            "true" => Kw::True,
            "false" => Kw::False,
            "null" => Kw::Null,
            "extends" => Kw::Extends,
            "class_name" => Kw::ClassName,
            "is" => Kw::Is,
            _ => return None,
        })
    }

    /// The keyword as written.
    pub fn as_str(self) -> &'static str {
        match self {
            Kw::Var => "var",
            Kw::Const => "const",
            Kw::Func => "func",
            Kw::Return => "return",
            Kw::If => "if",
            Kw::Elif => "elif",
            Kw::Else => "else",
            Kw::For => "for",
            Kw::In => "in",
            Kw::While => "while",
            Kw::Match => "match",
            Kw::Break => "break",
            Kw::Continue => "continue",
            Kw::Pass => "pass",
            Kw::And => "and",
            Kw::Or => "or",
            Kw::Not => "not",
            Kw::True => "true",
            Kw::False => "false",
            Kw::Null => "null",
            Kw::Extends => "extends",
            Kw::ClassName => "class_name",
            Kw::Is => "is",
        }
    }
}

/// A token.
#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    /// A name: variable, function, type…
    Ident(String),
    /// A keyword.
    Kw(Kw),
    /// An integer literal.
    Int(i64),
    /// A floating-point literal.
    Float(f64),
    /// A string literal (escapes already decoded).
    Str(String),
    /// An operator or punctuation, e.g. `+=`, `(`, `->`.
    Punct(&'static str),
    /// End of a logical line.
    Newline,
    /// The next lines are indented one level more.
    Indent,
    /// The next lines are indented one level less.
    Dedent,
    /// End of the source.
    Eof,
}

/// A token and where it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// The token.
    pub tok: Tok,
    /// Its position.
    pub span: Span,
}

/// Operators and punctuation, longest first so that `**=` wins over `**` and `*`.
const PUNCTS: [&str; 39] = [
    "**=", "<<=", ">>=", "==", "!=", "<=", ">=", "+=", "-=", "*=", "/=", "%=", "&&", "||", "->",
    ":=", "**", "<<", ">>", "&=", "|=", "+", "-", "*", "/", "%", "<", ">", "=", "!", "(", ")", "[",
    "]", "{", "}", ",", ":", ".",
];

/// Turns `source` into tokens.
pub fn lex(source: &str) -> Result<Vec<Token>, Diagnostic> {
    Lexer::new(source).run()
}

struct Lexer<'a> {
    src: &'a str,
    pos: usize,
    line: u32,
    line_start: usize,
    depth: u32,
    indents: Vec<(usize, Option<char>)>,
    out: Vec<Token>,
}

impl<'a> Lexer<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            pos: 0,
            line: 1,
            line_start: 0,
            depth: 0,
            indents: vec![(0, None)],
            out: Vec::new(),
        }
    }

    fn span_from(&self, start: usize) -> Span {
        Span {
            start: start as u32,
            end: self.pos as u32,
            line: self.line,
            col: self.src[self.line_start..start].chars().count() as u32 + 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn peek2(&self) -> Option<char> {
        let mut it = self.src[self.pos..].chars();
        it.next();
        it.next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn error(&self, start: usize, kind: ErrorKind) -> Diagnostic {
        let mut span = self.span_from(start);
        if span.end == span.start {
            span.end = span.start + 1;
        }
        Diagnostic { kind, span }
    }

    fn push(&mut self, tok: Tok, start: usize) {
        let span = self.span_from(start);
        self.out.push(Token { tok, span });
    }

    fn run(mut self) -> Result<Vec<Token>, Diagnostic> {
        let mut at_line_start = true;
        while self.pos < self.src.len() {
            if at_line_start {
                if self.indentation()? {
                    continue; // blank or comment-only line: the next line starts now
                }
                at_line_start = false;
            }
            let start = self.pos;
            let Some(c) = self.peek() else { break };
            match c {
                '\n' => {
                    self.bump();
                    if self.depth == 0
                        && !matches!(self.out.last().map(|t| &t.tok), Some(Tok::Newline) | None)
                    {
                        self.push(Tok::Newline, start);
                    }
                    self.line += 1;
                    self.line_start = self.pos;
                    // Inside brackets a new line continues the expression.
                    at_line_start = self.depth == 0;
                }
                ' ' | '\t' | '\r' => {
                    self.bump();
                }
                '#' => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.bump();
                    }
                }
                '\\' if matches!(self.peek2(), Some('\n') | Some('\r')) => {
                    // Line continuation.
                    self.bump();
                    if self.peek() == Some('\r') {
                        self.bump();
                    }
                    self.bump();
                    self.line += 1;
                    self.line_start = self.pos;
                }
                '"' | '\'' => self.string(c)?,
                c if c.is_ascii_digit() => self.number()?,
                '.' if self.peek2().is_some_and(|d| d.is_ascii_digit()) => self.number()?,
                c if c.is_alphabetic() || c == '_' => {
                    while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        self.bump();
                    }
                    let word = &self.src[start..self.pos];
                    let tok = match Kw::parse(word) {
                        Some(kw) => Tok::Kw(kw),
                        None => Tok::Ident(word.to_string()),
                    };
                    self.push(tok, start);
                }
                _ => {
                    let rest = &self.src[self.pos..];
                    let Some(p) = PUNCTS.iter().find(|p| rest.starts_with(*p)) else {
                        self.bump();
                        return Err(self.error(start, ErrorKind::UnexpectedChar(c)));
                    };
                    self.pos += p.len();
                    match *p {
                        "(" | "[" | "{" => self.depth += 1,
                        ")" | "]" | "}" => self.depth = self.depth.saturating_sub(1),
                        _ => {}
                    }
                    self.push(Tok::Punct(p), start);
                }
            }
        }
        let end = self.pos;
        if !matches!(self.out.last().map(|t| &t.tok), Some(Tok::Newline) | None) {
            self.push(Tok::Newline, end);
        }
        while self.indents.len() > 1 {
            self.indents.pop();
            self.push(Tok::Dedent, end);
        }
        self.push(Tok::Eof, end);
        Ok(self.out)
    }

    /// Reads the indentation of a new line and emits `Indent`/`Dedent`. Returns true when
    /// the line is blank or a comment (it is then skipped entirely).
    fn indentation(&mut self) -> Result<bool, Diagnostic> {
        let start = self.pos;
        let mut width = 0;
        let mut kind: Option<char> = None;
        let mut mixed = false;
        while let Some(c @ (' ' | '\t')) = self.peek() {
            self.bump();
            width += if c == '\t' { 4 } else { 1 };
            match kind {
                None => kind = Some(c),
                Some(k) if k != c => mixed = true,
                _ => {}
            }
        }
        match self.peek() {
            None | Some('\n') | Some('#') | Some('\r') => {
                // Blank or comment line: skip it up to (not including) the newline.
                while self.peek().is_some_and(|c| c != '\n') {
                    self.bump();
                }
                if self.peek() == Some('\n') {
                    self.bump();
                    self.line += 1;
                    self.line_start = self.pos;
                }
                return Ok(true);
            }
            _ => {}
        }
        if mixed {
            return Err(self.error(start, ErrorKind::MixedIndentation));
        }
        let (current, current_kind) = *self.indents.last().unwrap_or(&(0, None));
        if width > 0
            && let (Some(a), Some(b)) = (current_kind, kind)
            && a != b
        {
            return Err(self.error(start, ErrorKind::MixedIndentation));
        }
        if width > current {
            self.indents.push((width, kind));
            self.push(Tok::Indent, start);
        } else {
            while width < self.indents.last().map_or(0, |i| i.0) {
                self.indents.pop();
                self.push(Tok::Dedent, start);
            }
            if width != self.indents.last().map_or(0, |i| i.0) {
                return Err(self.error(start, ErrorKind::BadDedent));
            }
        }
        Ok(false)
    }

    fn string(&mut self, quote: char) -> Result<(), Diagnostic> {
        let start = self.pos;
        self.bump();
        let mut value = String::new();
        loop {
            match self.bump() {
                None | Some('\n') => {
                    return Err(self.error(start, ErrorKind::UnterminatedString));
                }
                Some(c) if c == quote => break,
                Some('\\') => {
                    let esc = self.bump();
                    value.push(match esc {
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some('\\') => '\\',
                        Some('"') => '"',
                        Some('\'') => '\'',
                        Some(other) => other,
                        None => return Err(self.error(start, ErrorKind::UnterminatedString)),
                    });
                }
                Some(c) => value.push(c),
            }
        }
        self.push(Tok::Str(value), start);
        Ok(())
    }

    fn number(&mut self) -> Result<(), Diagnostic> {
        let start = self.pos;
        let rest = &self.src[self.pos..];
        if rest.starts_with("0x") || rest.starts_with("0b") {
            let radix = if rest.starts_with("0x") { 16 } else { 2 };
            self.pos += 2;
            while self
                .peek()
                .is_some_and(|c| c.is_ascii_hexdigit() || c == '_')
            {
                self.bump();
            }
            let digits: String = self.src[start + 2..self.pos]
                .chars()
                .filter(|c| *c != '_')
                .collect();
            let n = i64::from_str_radix(&digits, radix)
                .map_err(|_| self.error(start, ErrorKind::BadNumber))?;
            self.push(Tok::Int(n), start);
            return Ok(());
        }
        let mut is_float = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '_' {
                self.bump();
            } else if c == '.'
                && !is_float
                && self
                    .peek2()
                    .is_none_or(|d| d.is_ascii_digit() || !d.is_alphabetic())
            {
                // `1.5` and `1.` are floats; `1.abs()` would be a method call (not taught).
                is_float = true;
                self.bump();
            } else if (c == 'e' || c == 'E')
                && self
                    .peek2()
                    .is_some_and(|d| d.is_ascii_digit() || d == '-' || d == '+')
            {
                is_float = true;
                self.bump();
                if matches!(self.peek(), Some('-') | Some('+')) {
                    self.bump();
                }
            } else {
                break;
            }
        }
        let text: String = self.src[start..self.pos]
            .chars()
            .filter(|c| *c != '_')
            .collect();
        let tok = if is_float {
            Tok::Float(
                text.parse()
                    .map_err(|_| self.error(start, ErrorKind::BadNumber))?,
            )
        } else {
            Tok::Int(
                text.parse()
                    .map_err(|_| self.error(start, ErrorKind::BadNumber))?,
            )
        };
        self.push(tok, start);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(src: &str) -> Vec<Tok> {
        lex(src)
            .expect("lexes")
            .into_iter()
            .map(|t| t.tok)
            .collect()
    }

    #[test]
    fn indentation_becomes_tokens() {
        let t = toks("func f():\n\tif x:\n\t\tpass\n\treturn\n");
        let shape: Vec<String> = t
            .iter()
            .map(|t| match t {
                Tok::Indent => ">".into(),
                Tok::Dedent => "<".into(),
                Tok::Newline => ";".into(),
                _ => ".".into(),
            })
            .collect();
        assert_eq!(shape.concat(), ".....;>...;>.;<.;<.");
    }

    #[test]
    fn comments_blank_lines_and_brackets_are_ignored() {
        let t = toks("var a = [1,\n  2] # list\n\n# only a comment\nvar b = 1.5");
        assert!(!t.contains(&Tok::Indent));
        assert_eq!(t.iter().filter(|t| **t == Tok::Newline).count(), 2);
        assert!(t.contains(&Tok::Float(1.5)));
    }

    #[test]
    fn strings_numbers_and_operators() {
        assert_eq!(
            toks("x += \"a\\n\" ** 0x1F"),
            [
                Tok::Ident("x".into()),
                Tok::Punct("+="),
                Tok::Str("a\n".into()),
                Tok::Punct("**"),
                Tok::Int(31),
                Tok::Newline,
                Tok::Eof
            ]
        );
        assert!(toks("1_000 2e3").contains(&Tok::Float(2000.0)));
    }

    #[test]
    fn spans_point_at_lines_and_columns() {
        let t = lex("var a = 1\n  print(a)").expect("lexes");
        let print = t
            .iter()
            .find(|t| t.tok == Tok::Ident("print".into()))
            .expect("found");
        assert_eq!((print.span.line, print.span.col), (2, 3));
    }

    #[test]
    fn indentation_errors() {
        assert_eq!(
            lex("func f():\n\t print(1)")
                .map(|_| ())
                .expect_err("should fail")
                .kind,
            ErrorKind::MixedIndentation
        );
        assert_eq!(
            lex("func f():\n    a\n  b")
                .map(|_| ())
                .expect_err("should fail")
                .kind,
            ErrorKind::BadDedent
        );
        let e = lex("print(\"oops)").map(|_| ()).expect_err("should fail");
        assert_eq!((e.kind, e.span.col), (ErrorKind::UnterminatedString, 7));
    }
}
