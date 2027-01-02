//! Automatic correction of the exercises and of the battles.

use crate::battles::Battle;
use crate::course::Exercise;
use crate::css::{self, parse_selectors};
use crate::render::{self, Document};
use crate::style::Style;
use serde::{Deserialize, Serialize};

/// What an exercise asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Check {
    /// At least so many elements match a selector.
    Has(&'static str, usize),
    /// Every element matching the selector contains text, and there is one.
    Text(&'static str),
    /// An element matching the selector has a non-empty attribute.
    Attr(&'static str, &'static str),
    /// Every element matching the selector has this style, and there is one.
    Style(&'static str, &'static str),
    /// A property is used somewhere.
    Uses(&'static str),
    /// The drawing is the same as the solution's, at least this much (from 0 to 1).
    Draw(f32),
    /// The code has no mistake.
    Clean,
}

impl Check {
    /// What is asked, in French or English. Code is between backquotes.
    pub fn describe(&self, fr: bool) -> String {
        match (self, fr) {
            (Check::Has(s, 1), true) => format!("La page contient un élément `{s}`"),
            (Check::Has(s, 1), false) => format!("The page has a `{s}` element"),
            (Check::Has(s, n), true) => format!("La page contient au moins {n} éléments `{s}`"),
            (Check::Has(s, n), false) => format!("The page has at least {n} `{s}` elements"),
            (Check::Text(s), true) => format!("Il y a du texte dans `{s}`"),
            (Check::Text(s), false) => format!("There is text in `{s}`"),
            (Check::Attr(s, a), true) => format!("`{s}` a un attribut `{a}`"),
            (Check::Attr(s, a), false) => format!("`{s}` has a `{a}` attribute"),
            (Check::Style(s, d), true) => format!("`{s}` a le style `{d}`"),
            (Check::Style(s, d), false) => format!("`{s}` has the style `{d}`"),
            (Check::Uses(p), true) => format!("Le code utilise `{p}`"),
            (Check::Uses(p), false) => format!("The code uses `{p}`"),
            (Check::Draw(_), true) => "Le dessin est identique au modèle".into(),
            (Check::Draw(_), false) => "The drawing is the same as the model".into(),
            (Check::Clean, true) => "Le code ne contient pas d'erreur".into(),
            (Check::Clean, false) => "The code has no mistake".into(),
        }
    }

    fn passes(&self, d: &Document, source: &str, similarity: Option<f32>) -> bool {
        let find = |s: &str| -> Vec<usize> {
            let found: Vec<Vec<bool>> = parse_selectors(s)
                .unwrap_or_default()
                .iter()
                .map(|s| s.matching(&d.page))
                .collect();
            d.page
                .elements()
                .filter(|e| found.iter().any(|f| f[*e]))
                .collect()
        };
        let all = |s: &str, f: &dyn Fn(usize) -> bool| {
            let found = find(s);
            !found.is_empty() && found.into_iter().all(f)
        };
        match self {
            Check::Has(s, n) => find(s).len() >= *n,
            Check::Text(s) => all(s, &|e| !d.page.text(e).trim().is_empty()),
            Check::Attr(s, a) => find(s).into_iter().any(|e| {
                d.page
                    .element(e)
                    .and_then(|e| e.attr(a))
                    .is_some_and(|v| !v.trim().is_empty())
            }),
            Check::Style(s, declaration) => all(s, &|e| {
                d.styles[e]
                    .as_ref()
                    .is_some_and(|x| has_style(&x.own, declaration))
            }),
            Check::Uses(p) => d
                .properties
                .iter()
                .any(|x| x == p || x.strip_prefix(p).is_some_and(|r| r.starts_with('-'))),
            Check::Draw(least) => similarity.is_some_and(|s| s >= *least),
            Check::Clean => d.problems(source, false).iter().all(|p| !p.is_error()),
        }
    }
}

/// Whether applying a declaration would change nothing. So `color: red` and
/// `color: #f00` are the same thing.
fn has_style(style: &Style, declaration: &str) -> bool {
    let wanted = css::parse_declarations(declaration, 0, &mut Vec::new());
    wanted.iter().all(|w| {
        let mut changed = style.clone();
        changed
            .apply(&w.name, &w.value, &Style::default())
            .is_ok_and(|()| changed == *style)
    })
}

/// The result of an exercise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// Every check passed.
    pub passed: bool,
    /// One result per check.
    pub checks: Vec<bool>,
    /// How close the drawing is, if the exercise has a model.
    pub similarity: Option<f32>,
}

/// Corrects an exercise.
pub fn exercise(ex: &Exercise, source: &str) -> Report {
    let d = render::read(source);
    let similarity = ex.has_drawing().then(|| {
        let model = render::read(ex.solution).draw();
        match (d.draw(), model) {
            (Some(a), Some(b)) => render::similarity(&a, &b),
            _ => 0.0,
        }
    });
    let checks: Vec<bool> = ex
        .checks
        .iter()
        .map(|c| c.passes(&d, source, similarity))
        .collect();
    Report {
        passed: checks.iter().all(|c| *c),
        checks,
        similarity,
    }
}

/// The result of a battle.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Score {
    /// How close the drawing is, from 0 to 1.
    pub similarity: f32,
    /// Characters of code, spaces and line breaks aside.
    pub chars: u32,
    /// From 0 to 3.
    pub stars: u8,
}

/// Similarity needed for the first star: the shape is recognizable and nearly in place.
pub const GOOD: f32 = 0.9;
/// Similarity needed for the others. Not 1: a few pixels on an edge are forgiven.
pub const PERFECT: f32 = 0.975;

/// Characters that count: spaces do not, so that tidy code costs nothing.
pub fn count_chars(source: &str) -> u32 {
    let n = source.chars().filter(|c| !c.is_whitespace()).count();
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Scores a battle.
pub fn battle(b: &Battle, source: &str) -> Score {
    let model = render::read(b.model).draw();
    let similarity = match (render::read(source).draw(), model) {
        (Some(a), Some(m)) => render::similarity(&a, &m),
        _ => 0.0,
    };
    let chars = count_chars(source);
    Score {
        similarity,
        chars,
        stars: stars(similarity, chars, b.par()),
    }
}

/// One star for a good copy, two for a perfect one, three if the code is also short.
pub fn stars(similarity: f32, chars: u32, par: u32) -> u8 {
    u8::from(similarity >= GOOD)
        + u8::from(similarity >= PERFECT)
        + u8::from(similarity >= PERFECT && chars <= par)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passes(c: Check, source: &str) -> bool {
        c.passes(&render::read(source), source, None)
    }

    #[test]
    fn styles_are_compared_by_meaning() {
        let page = "<style>p{color:#f00;margin:10px 20px}</style><p>x</p>";
        assert!(passes(Check::Style("p", "color: red"), page));
        assert!(passes(Check::Style("p", "margin: 10px 20px 10px"), page));
        assert!(!passes(Check::Style("p", "color: blue"), page));
        assert!(!passes(Check::Style("h1", "color: red"), page));
        let bold = "<h1 style='text-align: center'>x</h1>";
        assert!(passes(Check::Style("h1", "text-align: center"), bold));
        assert!(passes(Check::Uses("text-align"), bold));
    }

    #[test]
    fn structure_is_checked() {
        let page = "<ul><li>a</li><li> </li></ul><a href='x'>y</a>";
        assert!(passes(Check::Has("ul > li", 2), page));
        assert!(!passes(Check::Has("li", 3), page));
        assert!(!passes(Check::Text("li"), page));
        assert!(passes(Check::Attr("a", "href"), page));
        assert!(passes(Check::Clean, page) && !passes(Check::Clean, "<b>"));
    }

    #[test]
    fn stars_reward_precision_then_length() {
        assert_eq!(stars(0.5, 1, 100), 0);
        assert_eq!(stars(0.95, 1, 100), 1);
        assert_eq!(stars(1.0, 101, 100), 2);
        assert_eq!(stars(1.0, 100, 100), 3);
        assert_eq!(count_chars("a b\n\té"), 3);
    }
}
