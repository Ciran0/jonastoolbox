//! A small HTML reader: forgiving like a browser, but it says what is wrong.

use crate::problem::Kind;
use std::collections::HashMap;

/// Most nodes (elements and texts) read.
pub const MAX_NODES: usize = 400;
/// Deepest nesting of elements.
pub const MAX_DEPTH: usize = 32;

/// A node of the page.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    /// An element.
    Element(Element),
    /// Text, entities decoded.
    Text(String),
}

/// An element.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Element {
    /// Lower-case name.
    pub tag: String,
    /// Attributes, names in lower case.
    pub attrs: Vec<(String, String)>,
    /// Indices of its children in [`Page::nodes`].
    pub children: Vec<usize>,
    /// Parent.
    pub parent: Option<usize>,
    /// Byte offset in the source.
    pub at: usize,
    /// Place among its parent's elements, from 1.
    pub place: Place,
}

/// Where an element is among the elements of its parent, counted once for the whole page:
/// selectors such as `:nth-child()` ask for it very often.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// From the first.
    pub start: i32,
    /// From the last.
    pub end: i32,
    /// From the first with the same tag.
    pub start_of_type: i32,
    /// From the last with the same tag.
    pub end_of_type: i32,
}

/// An only child.
impl Default for Place {
    fn default() -> Self {
        Place {
            start: 1,
            end: 1,
            start_of_type: 1,
            end_of_type: 1,
        }
    }
}

impl Element {
    /// The value of an attribute.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// Whether the element has a class.
    pub fn has_class(&self, class: &str) -> bool {
        self.attr("class")
            .is_some_and(|c| c.split_whitespace().any(|x| x == class))
    }
}

/// A page: `nodes[0]` is `<html>`, `nodes[1]` is `<body>`.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    /// All nodes.
    pub nodes: Vec<Node>,
    /// Style sheets: text and its offset in the source.
    pub styles: Vec<(String, usize)>,
    /// Problems and their offset.
    pub problems: Vec<(usize, Kind)>,
}

impl Page {
    /// The element at an index, if it is one.
    pub fn element(&self, i: usize) -> Option<&Element> {
        match self.nodes.get(i) {
            Some(Node::Element(e)) => Some(e),
            _ => None,
        }
    }

    /// Indices of the elements written by the student (and `html` and `body`), in order.
    pub fn elements(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.nodes.len()).filter(|i| self.element(*i).is_some())
    }

    /// The text inside an element.
    pub fn text(&self, i: usize) -> String {
        match self.nodes.get(i) {
            Some(Node::Text(t)) => t.clone(),
            Some(Node::Element(e)) => e.children.iter().map(|c| self.text(*c)).collect(),
            None => String::new(),
        }
    }
}

const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

/// Elements that may stay open: the next one closes them.
const OPTIONAL_END: &[&str] = &["p", "li", "dt", "dd", "option", "tr", "td", "th"];

const KNOWN: &[&str] = &[
    "a",
    "abbr",
    "address",
    "area",
    "article",
    "aside",
    "audio",
    "b",
    "base",
    "bdi",
    "bdo",
    "blockquote",
    "body",
    "br",
    "button",
    "canvas",
    "caption",
    "center",
    "cite",
    "code",
    "col",
    "colgroup",
    "data",
    "datalist",
    "dd",
    "del",
    "details",
    "dfn",
    "dialog",
    "div",
    "dl",
    "dt",
    "em",
    "embed",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "header",
    "hr",
    "html",
    "i",
    "iframe",
    "img",
    "input",
    "ins",
    "kbd",
    "label",
    "legend",
    "li",
    "link",
    "main",
    "map",
    "mark",
    "menu",
    "meta",
    "meter",
    "nav",
    "noscript",
    "object",
    "ol",
    "optgroup",
    "option",
    "output",
    "p",
    "picture",
    "pre",
    "progress",
    "q",
    "s",
    "samp",
    "script",
    "section",
    "select",
    "small",
    "source",
    "span",
    "strong",
    "style",
    "sub",
    "summary",
    "sup",
    "svg",
    "table",
    "tbody",
    "td",
    "template",
    "textarea",
    "tfoot",
    "th",
    "thead",
    "time",
    "title",
    "tr",
    "track",
    "u",
    "ul",
    "var",
    "video",
    "wbr",
];

/// Elements that close an open `<p>`.
const CLOSES_P: &[&str] = &[
    "address",
    "article",
    "aside",
    "blockquote",
    "center",
    "details",
    "dialog",
    "div",
    "dl",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "main",
    "menu",
    "nav",
    "ol",
    "p",
    "pre",
    "section",
    "table",
    "ul",
];

/// Reads a page.
pub fn parse(source: &str) -> Page {
    let root = |tag: &str, parent, children| {
        Node::Element(Element {
            tag: tag.into(),
            parent,
            children,
            ..Element::default()
        })
    };
    let mut p = Parser {
        src: source,
        pos: 0,
        page: Page {
            nodes: vec![root("html", None, vec![1]), root("body", Some(0), vec![])],
            styles: Vec::new(),
            problems: Vec::new(),
        },
        open: vec![1],
        skipped: Vec::new(),
    };
    p.run();
    place(&mut p.page);
    p.page
}

/// Fills in the place of each element.
fn place(page: &mut Page) {
    for parent in 0..page.nodes.len() {
        let children = page
            .element(parent)
            .map_or(Vec::new(), |e| e.children.clone());
        for from_end in [false, true] {
            let mut count = 0;
            let mut by_tag: HashMap<String, i32> = HashMap::new();
            for n in 0..children.len() {
                let child = children[if from_end { children.len() - 1 - n } else { n }];
                let Some(Node::Element(e)) = page.nodes.get_mut(child) else {
                    continue;
                };
                count += 1;
                let same = by_tag.entry(e.tag.clone()).or_default();
                *same += 1;
                if from_end {
                    (e.place.end, e.place.end_of_type) = (count, *same);
                } else {
                    (e.place.start, e.place.start_of_type) = (count, *same);
                }
            }
        }
    }
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
    page: Page,
    /// Open elements, from the body.
    open: Vec<usize>,
    /// Elements left out because there are too many: their end tags are expected.
    skipped: Vec<String>,
}

impl Parser<'_> {
    fn rest(&self) -> &str {
        &self.src[self.pos..]
    }

    fn problem(&mut self, at: usize, kind: Kind) {
        if self.page.problems.len() < 50 {
            self.page.problems.push((at, kind));
        }
    }

    fn run(&mut self) {
        while self.pos < self.src.len() {
            let rest = self.rest();
            if rest.starts_with("<!--") {
                match rest.find("-->") {
                    Some(end) => self.pos += end + 3,
                    None => {
                        self.problem(self.pos, Kind::UnclosedComment);
                        self.pos = self.src.len();
                    }
                }
            } else if rest.starts_with("<!") {
                self.pos += rest.find('>').map_or(rest.len(), |e| e + 1);
            } else if rest.starts_with("</") {
                self.end_tag();
            } else if rest.starts_with('<')
                && rest[1..].starts_with(|c: char| c.is_ascii_alphabetic())
            {
                self.start_tag();
            } else {
                let skip = rest.chars().next().map_or(1, char::len_utf8);
                let end = rest[skip..].find('<').map_or(rest.len(), |e| e + skip);
                let text = decode(&rest[..end]);
                self.pos += end;
                self.add(Node::Text(text));
            }
        }
        let open: Vec<usize> = self.open.iter().skip(1).copied().collect();
        for i in open {
            if let Some(e) = self.page.element(i) {
                let (at, tag) = (e.at, e.tag.clone());
                if !OPTIONAL_END.contains(&tag.as_str()) {
                    self.problem(at, Kind::UnclosedTag(tag));
                }
            }
        }
    }

    /// The innermost open element.
    fn top(&self) -> usize {
        self.open.last().copied().unwrap_or(1)
    }

    fn add(&mut self, mut node: Node) -> usize {
        let (i, parent) = (self.page.nodes.len(), self.top());
        if let Node::Element(e) = &mut node {
            e.parent = Some(parent);
        }
        self.page.nodes.push(node);
        if let Some(Node::Element(e)) = self.page.nodes.get_mut(parent) {
            e.children.push(i);
        }
        i
    }

    fn name(&mut self) -> String {
        let rest = self.rest();
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .unwrap_or(rest.len());
        let name = rest[..end].to_ascii_lowercase();
        self.pos += end;
        name
    }

    fn end_tag(&mut self) {
        let at = self.pos;
        self.pos += 2;
        let tag = self.name();
        match self.rest().find(['>', '<']) {
            Some(e) if self.rest()[e..].starts_with('>') => self.pos += e + 1,
            other => {
                self.problem(at, Kind::BrokenTag);
                self.pos += other.unwrap_or(self.rest().len());
            }
        }
        if matches!(tag.as_str(), "html" | "body" | "head") {
            return;
        }
        if self.skipped.last() == Some(&tag) {
            self.skipped.pop();
            return;
        }
        let depth = self
            .open
            .iter()
            .skip(1)
            .rposition(|i| self.page.element(*i).is_some_and(|e| e.tag == tag));
        let Some(depth) = depth else {
            self.problem(at, Kind::StrayEndTag(tag));
            return;
        };
        for i in self.open.split_off(depth + 1).into_iter().skip(1) {
            if let Some(e) = self.page.element(i) {
                let (at, tag) = (e.at, e.tag.clone());
                if !OPTIONAL_END.contains(&tag.as_str()) {
                    self.problem(at, Kind::UnclosedTag(tag));
                }
            }
        }
    }

    fn start_tag(&mut self) {
        let at = self.pos;
        self.pos += 1;
        let tag = self.name();
        let (attrs, self_closed) = self.attributes(at);
        if matches!(tag.as_str(), "style" | "script" | "title" | "textarea") {
            let start = self.pos;
            let lower = self.rest().to_ascii_lowercase();
            let end = lower.find(&format!("</{tag}"));
            if end.is_none() {
                self.problem(at, Kind::UnclosedTag(tag.clone()));
            }
            let text = self.rest()[..end.unwrap_or(self.rest().len())].to_string();
            self.pos += text.len();
            if end.is_some() {
                self.pos += self.rest().find('>').map_or(self.rest().len(), |e| e + 1);
            }
            match tag.as_str() {
                "style" => self.page.styles.push((text, start)),
                "script" => self.problem(at, Kind::Unsupported("<script>".into())),
                _ => {}
            }
            return;
        }
        if matches!(tag.as_str(), "html" | "body" | "head") {
            let target = usize::from(tag == "body");
            if let (true, Some(Node::Element(e))) = (tag != "head", self.page.nodes.get_mut(target))
            {
                e.attrs.extend(attrs);
            }
            return;
        }
        if !KNOWN.contains(&tag.as_str()) {
            self.problem(at, Kind::UnknownTag(tag.clone()));
        }
        // A new paragraph or list item ends the previous one.
        let top_tag = |s: &Self| s.page.element(s.top()).map(|e| e.tag.clone());
        let top = top_tag(self).unwrap_or_default();
        if (top == "p" && CLOSES_P.contains(&tag.as_str()))
            || (top == tag && OPTIONAL_END.contains(&tag.as_str()))
            || (matches!(top.as_str(), "dt" | "dd") && matches!(tag.as_str(), "dt" | "dd"))
        {
            self.open.pop();
        }
        let void = VOID.contains(&tag.as_str()) || (self_closed && tag == "svg");
        if self.page.nodes.len() >= MAX_NODES || self.open.len() >= MAX_DEPTH {
            self.problem(at, Kind::TooHeavy);
            if !void {
                self.skipped.push(tag);
            }
            return;
        }
        let i = self.add(Node::Element(Element {
            tag,
            attrs,
            at,
            ..Element::default()
        }));
        if !void {
            self.open.push(i);
        }
    }

    /// The attributes up to `>`, and whether the tag ends with `/>`.
    fn attributes(&mut self, at: usize) -> (Vec<(String, String)>, bool) {
        let mut attrs: Vec<(String, String)> = Vec::new();
        loop {
            let rest = self.rest();
            self.pos += rest.len() - rest.trim_start().len();
            let rest = self.rest();
            if rest.is_empty() || rest.starts_with('<') {
                self.problem(at, Kind::BrokenTag);
                return (attrs, false);
            }
            if rest.starts_with('>') {
                self.pos += 1;
                return (attrs, false);
            }
            if rest.starts_with("/>") {
                self.pos += 2;
                return (attrs, true);
            }
            let end = rest
                .find(|c: char| c.is_whitespace() || "=></".contains(c))
                .unwrap_or(rest.len());
            if end == 0 {
                self.pos += 1;
                continue;
            }
            let name = rest[..end].to_ascii_lowercase();
            self.pos += end;
            let rest = self.rest();
            let after = rest.trim_start();
            let mut value = String::new();
            if let Some(v) = after.strip_prefix('=') {
                let v = v.trim_start();
                let start = rest.len() - v.len();
                let quote = v.chars().next().filter(|c| *c == '"' || *c == '\'');
                let len = match quote {
                    Some(q) => match v[1..].find(q) {
                        Some(e) => {
                            value = decode(&v[1..=e]);
                            e + 2
                        }
                        None => {
                            self.problem(at, Kind::BrokenTag);
                            self.pos = self.src.len();
                            return (attrs, false);
                        }
                    },
                    None => {
                        let e = v
                            .find(|c: char| c.is_whitespace() || c == '>')
                            .unwrap_or(v.len());
                        value = decode(&v[..e]);
                        e
                    }
                };
                self.pos += start + len;
            }
            if attrs.iter().all(|(n, _)| *n != name) {
                attrs.push((name, value));
            }
        }
    }
}

/// Decodes the usual entities.
fn decode(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&nbsp;", "\u{a0}"),
        ("&copy;", "©"),
        ("&eacute;", "é"),
        ("&amp;", "&"),
    ]
    .iter()
    .fold(s.to_string(), |s, (from, to)| s.replace(from, to))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(s: &str) -> Vec<Kind> {
        parse(s).problems.into_iter().map(|(_, k)| k).collect()
    }

    #[test]
    fn reads_a_page() {
        let p = parse(
            "<!doctype html><!-- hi --><h1 class='a b' id=x>Caf&eacute; &amp; thé</h1><style>p{}</style><img src=\"a.png\"><p>one<p>two",
        );
        assert!(p.problems.is_empty(), "{:?}", p.problems);
        let h1 = p.element(2).expect("h1");
        assert!(h1.has_class("b") && !h1.has_class("c") && h1.attr("id") == Some("x"));
        assert_eq!(p.text(2), "Café & thé");
        assert_eq!(p.styles[0].0, "p{}");
        let body = p.element(1).expect("body");
        assert_eq!(body.children.len(), 4);
    }

    #[test]
    fn says_what_is_wrong() {
        assert_eq!(kinds("<div><b>x</div>"), [Kind::UnclosedTag("b".into())]);
        assert_eq!(kinds("<div>"), [Kind::UnclosedTag("div".into())]);
        assert_eq!(kinds("x</i>"), [Kind::StrayEndTag("i".into())]);
        assert_eq!(kinds("<dvi></dvi>"), [Kind::UnknownTag("dvi".into())]);
        assert_eq!(
            kinds("<div"),
            [Kind::BrokenTag, Kind::UnclosedTag("div".into())]
        );
        assert_eq!(kinds("<!-- a"), [Kind::UnclosedComment]);
        assert_eq!(kinds("<style>a{"), [Kind::UnclosedTag("style".into())]);
    }

    #[test]
    fn deep_nesting_is_bounded() {
        let p = parse(&"<div>".repeat(2_000));
        assert!(p.nodes.len() <= MAX_DEPTH + 2);
        let p = parse(&"<i></i>".repeat(2_000));
        assert!(p.nodes.len() <= MAX_NODES);
    }
}
