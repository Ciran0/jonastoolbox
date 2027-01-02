//! A small CSS reader: rules, selectors and values.

use crate::html::Page;
use crate::problem::Kind;

/// Most rules read.
const MAX_RULES: usize = 300;
/// Deepest nesting of parentheses.
const MAX_NESTING: usize = 12;

/// A piece of a value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A word, in lower case.
    Ident(String),
    /// `#abc`, without the `#`.
    Hash(String),
    /// A number and its unit (`%` included), in lower case.
    Num(f32, String),
    /// A quoted string.
    Str(String),
    /// A function and its arguments; parentheses alone have an empty name.
    Func(String, Vec<Value>),
    /// `,`, `/`, `+`, `-`, `*`.
    Delim(char),
}

/// A property and its value.
#[derive(Debug, Clone, PartialEq)]
pub struct Declaration {
    /// The property, in lower case (variables keep their case).
    pub name: String,
    /// Its value.
    pub value: Vec<Value>,
    /// The value as written.
    pub text: String,
    /// `!important`.
    pub important: bool,
    /// Byte offset in the source.
    pub at: usize,
}

/// A rule: selectors and declarations.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    /// Its selectors.
    pub selectors: Vec<Selector>,
    /// Its declarations.
    pub declarations: Vec<Declaration>,
    /// Byte offset in the source.
    pub at: usize,
}

/// A complex selector such as `.a > p::before`.
#[derive(Debug, Clone, PartialEq)]
pub struct Selector {
    /// From left to right; the combinator is the one before the part (' ' for the first).
    parts: Vec<(char, Vec<Simple>)>,
    /// The pseudo-element: `before` or `after`.
    pub pseudo: Option<&'static str>,
    /// The selector as written.
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
enum Simple {
    Any,
    Tag(String),
    Class(String),
    Id(String),
    Attr(String, Option<String>),
    /// Position `a·n + b`, from the end, among the same tag only.
    Nth(i32, i32, bool, bool),
    Only,
    Root,
    Empty,
    Not(Vec<Vec<Simple>>),
    Is(Vec<Vec<Simple>>),
    /// `:hover` and the like: valid, never true here.
    Never,
}

impl Selector {
    /// Ids, classes, tags: compared in this order.
    pub fn specificity(&self) -> (u32, u32, u32) {
        fn add(s: &[Simple], t: &mut (u32, u32, u32)) {
            for x in s {
                match x {
                    Simple::Any => {}
                    Simple::Tag(_) => t.2 += 1,
                    Simple::Id(_) => t.0 += 1,
                    Simple::Not(l) | Simple::Is(l) => {
                        let best = l.iter().map(|s| {
                            let mut t = (0, 0, 0);
                            add(s, &mut t);
                            t
                        });
                        let best = best.max().unwrap_or_default();
                        *t = (t.0 + best.0, t.1 + best.1, t.2 + best.2);
                    }
                    _ => t.1 += 1,
                }
            }
        }
        let mut t = (0, 0, u32::from(self.pseudo.is_some()));
        for (_, s) in &self.parts {
            add(s, &mut t);
        }
        t
    }

    /// Which nodes of the page match (the pseudo-element is ignored). The parts are
    /// matched from left to right, each on the whole page: the time stays in proportion
    /// to the page, whatever the selector.
    pub fn matching(&self, page: &Page) -> Vec<bool> {
        let count = page.nodes.len();
        let mut found = vec![true; count];
        for (n, (combinator, simples)) in self.parts.iter().enumerate() {
            // The elements that have what the combinator asks for.
            let mut linked = vec![n == 0; count];
            for e in page.elements().filter(|_| n > 0) {
                match combinator {
                    '+' | '~' => {
                        let mut before = false;
                        for c in page.element(e).map_or(&[][..], |e| &e.children) {
                            if page.element(*c).is_some() {
                                linked[*c] = before;
                                before = found[*c] || (before && *combinator == '~');
                            }
                        }
                    }
                    // A parent comes before its children.
                    _ => {
                        if let Some(p) = page.element(e).and_then(|e| e.parent) {
                            linked[e] = found[p] || (*combinator != '>' && linked[p]);
                        }
                    }
                }
            }
            found = (0..count)
                .map(|e| {
                    linked[e]
                        && page.element(e).is_some()
                        && simples.iter().all(|s| matches(s, page, e))
                })
                .collect();
        }
        found
    }
}

fn matches(s: &Simple, page: &Page, i: usize) -> bool {
    let Some(e) = page.element(i) else {
        return false;
    };
    match s {
        Simple::Any => true,
        Simple::Tag(t) => e.tag == *t,
        Simple::Class(c) => e.has_class(c),
        Simple::Id(id) => e.attr("id") == Some(id),
        Simple::Attr(n, v) => e.attr(n).is_some_and(|x| v.as_ref().is_none_or(|v| x == v)),
        Simple::Nth(a, b, from_end, same_tag) => {
            let position = match (from_end, same_tag) {
                (false, false) => e.place.start,
                (true, false) => e.place.end,
                (false, true) => e.place.start_of_type,
                (true, true) => e.place.end_of_type,
            };
            let d = position - b;
            if *a == 0 {
                d == 0
            } else {
                d % a == 0 && d / a >= 0
            }
        }
        Simple::Only => e.place.start == 1 && e.place.end == 1,
        Simple::Root => i == 0,
        Simple::Empty => e.children.is_empty(),
        Simple::Not(l) => !l.iter().any(|s| s.iter().all(|s| matches(s, page, i))),
        Simple::Is(l) => l.iter().any(|s| s.iter().all(|s| matches(s, page, i))),
        Simple::Never => false,
    }
}

/// Reads a list of selectors separated by commas.
pub fn parse_selectors(text: &str) -> Result<Vec<Selector>, Kind> {
    split_top(text, ',')
        .into_iter()
        .map(|(_, s)| parse_selector(s.trim()).ok_or_else(|| Kind::BadSelector(short(s.trim()))))
        .collect()
}

fn parse_selector(text: &str) -> Option<Selector> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut parts = Vec::new();
    let mut combinator = ' ';
    let mut pseudo = None;
    while i < chars.len() {
        let simples = compound(&chars, &mut i, &mut pseudo, 0)?;
        parts.push((combinator, simples));
        let start = i;
        while chars.get(i).is_some_and(|c| c.is_whitespace()) {
            i += 1;
        }
        combinator = ' ';
        if let Some(c @ ('>' | '+' | '~')) = chars.get(i) {
            combinator = *c;
            i += 1;
            while chars.get(i).is_some_and(|c| c.is_whitespace()) {
                i += 1;
            }
            if i == chars.len() {
                return None;
            }
        } else if start == i && i < chars.len() {
            return None;
        }
        if pseudo.is_some() && i < chars.len() {
            return None;
        }
    }
    (!parts.is_empty() && parts.len() <= 10).then(|| Selector {
        parts,
        pseudo,
        text: text.to_string(),
    })
}

fn word(chars: &[char], i: &mut usize) -> Option<String> {
    let start = *i;
    while chars
        .get(*i)
        .is_some_and(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
    {
        *i += 1;
    }
    (*i > start).then(|| chars[start..*i].iter().collect())
}

fn compound(
    chars: &[char],
    i: &mut usize,
    pseudo: &mut Option<&'static str>,
    depth: usize,
) -> Option<Vec<Simple>> {
    let mut out = Vec::new();
    while let Some(c) = chars.get(*i) {
        match c {
            '*' => {
                *i += 1;
                out.push(Simple::Any);
            }
            '.' => {
                *i += 1;
                out.push(Simple::Class(word(chars, i)?));
            }
            '#' => {
                *i += 1;
                out.push(Simple::Id(word(chars, i)?));
            }
            '[' => {
                let end = chars[*i..].iter().position(|c| *c == ']')? + *i;
                let inner: String = chars[*i + 1..end].iter().collect();
                *i = end + 1;
                let (name, value) = match inner.split_once('=') {
                    Some((n, v)) => (n, Some(v.trim().trim_matches(['"', '\'']).to_string())),
                    None => (inner.as_str(), None),
                };
                out.push(Simple::Attr(name.trim().to_ascii_lowercase(), value));
            }
            ':' => {
                *i += 1;
                let double = chars.get(*i) == Some(&':');
                *i += usize::from(double);
                let name = word(chars, i)?.to_ascii_lowercase();
                let arg = if chars.get(*i) == Some(&'(') {
                    let mut level = 0;
                    let end = chars[*i..].iter().position(|c| {
                        level += i32::from(*c == '(') - i32::from(*c == ')');
                        level == 0
                    })? + *i;
                    let arg: String = chars[*i + 1..end].iter().collect();
                    *i = end + 1;
                    Some(arg)
                } else {
                    None
                };
                match name.as_str() {
                    "before" => *pseudo = Some("before"),
                    "after" => *pseudo = Some("after"),
                    _ if double => return None,
                    _ => out.push(pseudo_class(&name, arg.as_deref(), depth)?),
                }
            }
            c if c.is_alphanumeric() && out.is_empty() => {
                out.push(Simple::Tag(word(chars, i)?.to_ascii_lowercase()));
            }
            _ => break,
        }
    }
    (!out.is_empty() || pseudo.is_some()).then_some(out)
}

fn pseudo_class(name: &str, arg: Option<&str>, depth: usize) -> Option<Simple> {
    let list = |arg: &str| -> Option<Vec<Vec<Simple>>> {
        if depth >= 2 {
            return None;
        }
        split_top(arg, ',')
            .into_iter()
            .map(|(_, s)| {
                let chars: Vec<char> = s.trim().chars().collect();
                let mut i = 0;
                let c = compound(&chars, &mut i, &mut None, depth + 1)?;
                (i == chars.len()).then_some(c)
            })
            .collect()
    };
    Some(match (name, arg) {
        ("first-child", None) => Simple::Nth(0, 1, false, false),
        ("last-child", None) => Simple::Nth(0, 1, true, false),
        ("first-of-type", None) => Simple::Nth(0, 1, false, true),
        ("last-of-type", None) => Simple::Nth(0, 1, true, true),
        ("only-child", None) => Simple::Only,
        ("root", None) => Simple::Root,
        ("empty", None) => Simple::Empty,
        ("nth-child", Some(a)) => nth(a, false, false)?,
        ("nth-last-child", Some(a)) => nth(a, true, false)?,
        ("nth-of-type", Some(a)) => nth(a, false, true)?,
        ("nth-last-of-type", Some(a)) => nth(a, true, true)?,
        ("not", Some(a)) => Simple::Not(list(a)?),
        ("is" | "where", Some(a)) => Simple::Is(list(a)?),
        (
            "hover" | "focus" | "active" | "visited" | "link" | "checked" | "disabled"
            | "focus-visible" | "focus-within" | "target",
            None,
        ) => Simple::Never,
        _ => return None,
    })
}

fn nth(arg: &str, from_end: bool, same_tag: bool) -> Option<Simple> {
    let a: String = arg
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase();
    let small = |s: &str| s.parse::<i32>().ok().filter(|n| n.abs() <= 10_000);
    let (a, b) = match a.as_str() {
        "odd" => (2, 1),
        "even" => (2, 0),
        _ => match a.split_once('n') {
            Some((a, b)) => (
                match a {
                    "" | "+" => 1,
                    "-" => -1,
                    a => small(a)?,
                },
                if b.is_empty() { 0 } else { small(b)? },
            ),
            None => (0, small(&a)?),
        },
    };
    Some(Simple::Nth(a, b, from_end, same_tag))
}

/// The start of a text, for a message.
fn short(s: &str) -> String {
    let one_line = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out: String = one_line.chars().take(40).collect();
    if out.len() < one_line.len() {
        out.push('…');
    }
    out
}

/// Splits at a separator, outside parentheses and strings; gives offsets too.
fn split_top(text: &str, separator: char) -> Vec<(usize, &str)> {
    let (mut out, mut start, mut level, mut quote) = (Vec::new(), 0, 0i32, None);
    for (i, c) in text.char_indices() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(') => level += 1,
            (None, ')') => level -= 1,
            (None, _) if c == separator && level <= 0 => {
                out.push((start, &text[start..i]));
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push((start, &text[start..]));
    out
}

/// Replaces comments by spaces, so that offsets stay the same.
fn blank_comments(text: &str, at: usize, problems: &mut Vec<(usize, Kind)>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        let end = match rest[start + 2..].find("*/") {
            Some(e) => start + 2 + e + 2,
            None => {
                problems.push((at + text.len() - rest.len() + start, Kind::UnclosedComment));
                rest.len()
            }
        };
        out.extend(
            rest[start..end]
                .bytes()
                .map(|b| if b == b'\n' { '\n' } else { ' ' }),
        );
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// Reads a style sheet found at an offset of the source.
pub fn parse(source: &str, at: usize, problems: &mut Vec<(usize, Kind)>) -> Vec<Rule> {
    let text = blank_comments(source, at, problems);
    let mut rules = Vec::new();
    let mut pos = 0;
    while pos < text.len() && rules.len() < MAX_RULES && problems.len() < 50 {
        let rest = &text[pos..];
        let lead = rest.len() - rest.trim_start().len();
        let start = pos + lead;
        let rest = &text[start..];
        if rest.is_empty() {
            break;
        }
        if let Some(r) = rest.strip_prefix('}') {
            problems.push((at + start, Kind::BadSelector("}".into())));
            pos = text.len() - r.len();
            continue;
        }
        let Some(open) = rest.find(['{', ';']) else {
            problems.push((at + start, Kind::BadSelector(short(rest))));
            break;
        };
        let prelude = rest[..open].trim();
        if rest[open..].starts_with(';') {
            let kind = if prelude.starts_with('@') {
                Kind::Unsupported(short(prelude))
            } else {
                Kind::BadSelector(short(prelude))
            };
            problems.push((at + start, kind));
            pos = start + open + 1;
            continue;
        }
        let body_at = start + open + 1;
        let body = &text[body_at..];
        if prelude.starts_with('@') {
            problems.push((at + start, Kind::Unsupported(short(prelude))));
            let mut level = 1;
            let end = body.find(|c| {
                level += i32::from(c == '{') - i32::from(c == '}');
                level == 0
            });
            pos = body_at + end.map_or(body.len(), |e| e + 1);
            continue;
        }
        let end = body.find(['}', '{']);
        let body = match end {
            Some(e) if body[e..].starts_with('}') => {
                pos = body_at + e + 1;
                &body[..e]
            }
            // Another rule starts inside: the `}` was forgotten. The selector of the next
            // rule is what follows the last `;`.
            Some(e) => {
                problems.push((at + start, Kind::MissingBrace));
                let cut = body[..e].rfind([';', '\n']).map_or(0, |c| c + 1);
                let cut = if body[cut..e].trim().is_empty() {
                    0
                } else {
                    cut
                };
                pos = body_at + if cut == 0 { e + 1 } else { cut };
                &body[..cut]
            }
            None => {
                problems.push((at + start, Kind::MissingBrace));
                pos = text.len();
                body
            }
        };
        let declarations = parse_declarations(body, at + body_at, problems);
        match parse_selectors(prelude) {
            Ok(selectors) => rules.push(Rule {
                selectors,
                declarations,
                at: at + start,
            }),
            Err(k) => problems.push((at + start, k)),
        }
    }
    rules
}

/// Reads declarations separated by `;` (a rule's body or a `style` attribute).
pub fn parse_declarations(
    body: &str,
    at: usize,
    problems: &mut Vec<(usize, Kind)>,
) -> Vec<Declaration> {
    let mut out = Vec::new();
    for (offset, piece) in split_top(body, ';') {
        let text = piece.trim();
        if text.is_empty() {
            continue;
        }
        let at = at + offset + (piece.len() - piece.trim_start().len());
        let Some((name, value)) = text.split_once(':') else {
            problems.push((at, Kind::MissingColon(short(text))));
            continue;
        };
        // "a: b \n c: d": a semicolon is missing at the end of the first line.
        let mut before = 0;
        let forgotten = split_top(value, '\n').iter().skip(1).any(|(start, line)| {
            before = *start;
            line.split_once(':').is_some_and(|(n, _)| {
                let n = n.trim();
                !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            })
        });
        if forgotten {
            let line_end = text.len() - value.len() + before - 1;
            problems.push((at + line_end, Kind::MissingSemicolon));
            continue;
        }
        let name = name.trim();
        let name = if name.starts_with("--") {
            name.to_string()
        } else {
            name.to_ascii_lowercase()
        };
        let mut value = value.trim();
        let important = value.to_ascii_lowercase().ends_with("!important");
        if important {
            value = value[..value.len() - "!important".len()].trim_end();
        }
        let parsed = parse_value(value);
        match parsed {
            Some(v) if !v.is_empty() => out.push(Declaration {
                name,
                value: v,
                text: short(value),
                important,
                at,
            }),
            _ => problems.push((at, Kind::BadValue(name, short(value)))),
        }
    }
    out
}

/// Reads a value.
pub fn parse_value(text: &str) -> Option<Vec<Value>> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let v = values(&chars, &mut i, 0)?;
    (i == chars.len()).then_some(v)
}

fn values(c: &[char], i: &mut usize, depth: usize) -> Option<Vec<Value>> {
    if depth > MAX_NESTING {
        return None;
    }
    let mut out = Vec::new();
    while let Some(&ch) = c.get(*i) {
        let next = c.get(*i + 1).copied().unwrap_or(' ');
        let after = c.get(*i + 2).copied().unwrap_or(' ');
        let number = ch.is_ascii_digit()
            || (ch == '.' && next.is_ascii_digit())
            || ((ch == '-' || ch == '+')
                && (next.is_ascii_digit() || (next == '.' && after.is_ascii_digit())));
        if ch.is_whitespace() {
            *i += 1;
        } else if ch == ')' {
            return (depth > 0).then_some(out);
        } else if number {
            let start = *i;
            *i += 1;
            while c.get(*i).is_some_and(|d| d.is_ascii_digit() || *d == '.') {
                *i += 1;
            }
            let n: f32 = c[start..*i].iter().collect::<String>().parse().ok()?;
            let unit = if c.get(*i) == Some(&'%') {
                *i += 1;
                "%".to_string()
            } else {
                let start = *i;
                while c.get(*i).is_some_and(char::is_ascii_alphabetic) {
                    *i += 1;
                }
                c[start..*i].iter().collect::<String>().to_ascii_lowercase()
            };
            out.push(Value::Num(n.clamp(-100_000.0, 100_000.0), unit));
        } else if ch == '#' {
            *i += 1;
            out.push(Value::Hash(word(c, i)?));
        } else if ch == '"' || ch == '\'' {
            let end = c[*i + 1..].iter().position(|x| *x == ch)? + *i + 1;
            out.push(Value::Str(c[*i + 1..end].iter().collect()));
            *i = end + 1;
        } else if ch.is_alphabetic() || ((ch == '-' || ch == '_') && !next.is_whitespace()) {
            let name = word(c, i)?;
            if c.get(*i) == Some(&'(') {
                *i += 1;
                let name = name.to_ascii_lowercase();
                if name == "url" {
                    *i = c[*i..].iter().position(|x| *x == ')')? + *i + 1;
                    out.push(Value::Func(name, Vec::new()));
                    continue;
                }
                let args = values(c, i, depth + 1)?;
                (c.get(*i) == Some(&')')).then_some(())?;
                *i += 1;
                out.push(Value::Func(name, args));
            } else if name.starts_with("--") {
                out.push(Value::Ident(name));
            } else {
                out.push(Value::Ident(name.to_ascii_lowercase()));
            }
        } else if ch == '(' {
            *i += 1;
            let args = values(c, i, depth + 1)?;
            (c.get(*i) == Some(&')')).then_some(())?;
            *i += 1;
            out.push(Value::Func(String::new(), args));
        } else if ",/+-*".contains(ch) {
            *i += 1;
            out.push(Value::Delim(ch));
        } else {
            return None;
        }
    }
    (depth == 0).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::html;

    fn kinds(s: &str) -> Vec<Kind> {
        let mut p = Vec::new();
        parse(s, 0, &mut p);
        p.into_iter().map(|(_, k)| k).collect()
    }

    #[test]
    fn values_are_split() {
        assert_eq!(
            parse_value("1px solid #fFf"),
            Some(vec![
                Value::Num(1.0, "px".into()),
                Value::Ident("solid".into()),
                Value::Hash("fFf".into())
            ])
        );
        assert!(parse_value("calc(50% - (10px + 2em) * 2)").is_some());
        assert_eq!(parse_value("rgb(1, 2"), None);
        assert_eq!(parse_value("a)"), None);
        assert_eq!(parse_value(&"(".repeat(5_000)), None);
    }

    #[test]
    fn mistakes_are_named() {
        assert!(kinds("/* x */ a { color: red; top: 0 } b{}").is_empty());
        assert_eq!(kinds("a { color: red\n top: 0 }"), [Kind::MissingSemicolon]);
        assert_eq!(
            kinds("a { color red }"),
            [Kind::MissingColon("color red".into())]
        );
        assert_eq!(kinds("a { color: red; "), [Kind::MissingBrace]);
        assert_eq!(kinds("a { color: red;\nb { top: 0 }"), [Kind::MissingBrace]);
        assert_eq!(kinds("a & b {}"), [Kind::BadSelector("a & b".into())]);
        assert!(matches!(
            kinds("@media x { a { top: 0 } } b{}")[..],
            [Kind::Unsupported(_)]
        ));
        let mut p = Vec::new();
        let rules = parse("a { color: red;\nb { top: 0 }", 0, &mut p);
        assert_eq!(rules.len(), 2, "the second rule still counts");
    }

    #[test]
    fn selectors_match() {
        let page =
            html::parse("<div id=a class='x y'><p>1</p><p>2</p><i>3</i></div><p class=x>4</p>");
        let count = |s: &str| {
            let sel = parse_selectors(s).expect(s);
            let found: Vec<_> = sel.iter().map(|s| s.matching(&page)).collect();
            page.elements()
                .filter(|e| found.iter().any(|f| f[*e]))
                .count()
        };
        for (s, n) in [
            ("p", 3),
            (".x", 2),
            (".x.y", 1),
            ("#a p", 2),
            ("body > p", 1),
            ("p + i", 1),
            ("p ~ *", 2),
            ("div p:first-child", 1),
            ("p:nth-child(2n)", 2),
            ("#a :not(p)", 1),
            ("p, i", 4),
            ("p:hover", 0),
            ("div::before", 1),
            ("[class=x]", 1),
            (":is(p, i):last-child", 2),
        ] {
            assert_eq!(count(s), n, "{s}");
        }
        for s in ["", "a,,b", "> p", "p >", "..a", "p::before b"] {
            assert!(parse_selectors(s).is_err(), "{s:?}");
        }
        let spec = |s: &str| parse_selectors(s).expect(s)[0].specificity();
        assert!(spec("#a") > spec(".a.b") && spec(".a") > spec("div p"));
    }

    #[test]
    fn places_among_siblings() {
        // 2: h1, 4: first p, 5: b in it, 6: second p, 7: i, 8: third p. The text (3) does
        // not count.
        let page = html::parse("<h1></h1>text<p><b></b></p><p></p><i></i><p></p>");
        for (selector, expected) in [
            ("body>:nth-child(2)", vec![4]),
            ("p:nth-child(2n+1)", vec![6, 8]),
            (":nth-last-child(2)", vec![7]),
            ("p:nth-of-type(2)", vec![6]),
            ("p:nth-last-of-type(-n+2)", vec![6, 8]),
            ("p:first-of-type", vec![4]),
            ("p :only-child", vec![5]),
            ("p:only-child", vec![]),
        ] {
            let found = parse_selectors(selector).expect(selector)[0].matching(&page);
            let found: Vec<usize> = (0..found.len()).filter(|i| found[*i]).collect();
            assert_eq!(found, expected, "{selector}");
        }
    }
}
