//! Which declarations apply to which element, and the resulting style of each.

use crate::css::{self, Declaration, Rule, Value};
use crate::html::{Node, Page};
use crate::problem::Kind;
use crate::style::{Bad, Display, Len, Style, closest};
use std::collections::BTreeMap;

/// Most pieces in a value once its variables are replaced.
const MAX_VALUE: usize = 400;

/// Most pieces written in the place of variables, for a whole page.
const MAX_REPLACED: usize = 200_000;

type Variables = BTreeMap<String, Vec<Value>>;

/// What decides between two declarations: `!important`, in a `style` attribute, the
/// precision of the selector, the order in the code.
type Weight = (bool, bool, (u32, u32, u32), usize);

/// The style of an element and of its two pseudo-elements.
#[derive(Debug, Clone)]
pub struct Styled {
    /// The element itself.
    pub own: Style,
    /// `::before`, if it exists.
    pub before: Option<Style>,
    /// `::after`, if it exists.
    pub after: Option<Style>,
}

/// The browser's own style of a tag.
fn defaults(tag: &str, s: &mut Style) {
    let margins = |s: &mut Style, em: f32| {
        let m = Some(Len::px(em * s.font_size));
        s.margin = [m, Some(Len::default()), m, Some(Len::default())];
    };
    s.display = match tag {
        "html" | "body" | "address" | "article" | "aside" | "blockquote" | "center" | "dd"
        | "details" | "dialog" | "div" | "dl" | "dt" | "fieldset" | "figcaption" | "figure"
        | "footer" | "form" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "header" | "hr" | "li"
        | "main" | "menu" | "nav" | "ol" | "p" | "pre" | "section" | "summary" | "ul" | "table" => {
            Display::Block
        }
        "head" | "link" | "meta" | "base" | "template" | "datalist" | "noscript" | "area"
        | "source" | "track" | "br" | "wbr" => Display::None,
        _ => Display::Inline,
    };
    match tag {
        "body" => s.margin = [Some(Len::px(8.0)); 4],
        "p" | "ul" | "ol" | "dl" | "pre" | "menu" => margins(s, 1.0),
        "blockquote" | "figure" => {
            margins(s, 1.0);
            s.margin[1] = Some(Len::px(40.0));
            s.margin[3] = Some(Len::px(40.0));
        }
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
            let (size, margin) = match tag {
                "h1" => (2.0, 0.67),
                "h2" => (1.5, 0.83),
                "h3" => (1.17, 1.0),
                "h4" => (1.0, 1.33),
                "h5" => (0.83, 1.67),
                _ => (0.67, 2.33),
            };
            s.font_size *= size;
            margins(s, margin);
        }
        "dd" => s.margin[3] = Some(Len::px(40.0)),
        _ => {}
    }
    if matches!(tag, "ul" | "ol" | "menu") {
        s.padding[3] = Len::px(40.0);
    }
    let bold = matches!(
        tag,
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "b" | "strong" | "th"
    );
    let italic = matches!(tag, "i" | "em" | "cite" | "dfn" | "var" | "address");
    for (on, name, value) in [
        (bold, "font-weight", "bold"),
        (italic, "font-style", "italic"),
    ] {
        if on {
            let parent = s.clone();
            // Known properties: this cannot fail.
            let _ = s.apply(name, &[Value::Ident(value.into())], &parent);
        }
    }
}

/// Replaces `var(--x)` by its value. `None`: unknown variable, or too long.
fn substitute(v: &[Value], vars: &Variables, depth: usize, size: &mut usize) -> Option<Vec<Value>> {
    if depth > 8 {
        return None;
    }
    let mut out = Vec::new();
    for x in v {
        *size += 1;
        if *size > MAX_VALUE {
            return None;
        }
        match x {
            Value::Func(name, args) if name == "var" => {
                let Some(Value::Ident(var)) = args.first() else {
                    return None;
                };
                let value = match (vars.get(var), args.get(1)) {
                    (Some(v), _) => v.as_slice(),
                    (None, Some(Value::Delim(','))) => &args[2..],
                    _ => return None,
                };
                out.extend(substitute(value, vars, depth + 1, size)?);
            }
            Value::Func(name, args) => out.push(Value::Func(
                name.clone(),
                substitute(args, vars, depth + 1, size)?,
            )),
            x => out.push(x.clone()),
        }
    }
    Some(out)
}

fn uses_variables(v: &[Value]) -> bool {
    v.iter().any(|x| match x {
        Value::Func(name, args) => name == "var" || uses_variables(args),
        _ => false,
    })
}

/// Reports the declarations that have no effect.
fn check(declarations: &[Declaration], problems: &mut Vec<(usize, Kind)>) {
    let mut scratch = Style::default();
    for d in declarations {
        if d.name.starts_with("--") || problems.len() >= 50 {
            continue;
        }
        let value = if uses_variables(&d.value) {
            // Checked for real when applied; here, only the name of the property.
            vec![Value::Ident("initial".into())]
        } else {
            d.value.clone()
        };
        let variables = uses_variables(&d.value);
        let kind = match scratch.apply(&d.name, &value, &Style::default()) {
            Ok(()) => continue,
            Err(Bad::UnknownProperty) => Kind::UnknownProperty(d.name.clone(), closest(&d.name)),
            Err(_) if variables => continue,
            Err(Bad::Value) => Kind::BadValue(d.name.clone(), d.text.clone()),
            Err(Bad::Unit) => Kind::MissingUnit(d.name.clone(), d.text.clone()),
            Err(Bad::Unsupported) => Kind::Unsupported(format!("{}: {}", d.name, d.text)),
        };
        problems.push((d.at, kind));
    }
}

/// The rules of a page, in order; adds the problems of its CSS to the page's.
pub fn rules(page: &mut Page) -> Vec<Rule> {
    let mut problems = std::mem::take(&mut page.problems);
    let mut rules = Vec::new();
    for (text, at) in &page.styles {
        rules.extend(css::parse(text, *at, &mut problems));
    }
    for r in &rules {
        check(&r.declarations, &mut problems);
        for s in &r.selectors {
            if !s.text.contains(':') && !s.matching(page).contains(&true) {
                problems.push((r.at, Kind::NoMatch(s.text.clone())));
            }
        }
    }
    page.problems = problems;
    rules
}

/// The style of every node of the page (`None` for texts).
pub fn styles(page: &mut Page, rules: &[Rule]) -> Vec<Option<Styled>> {
    // For each node and pseudo-element, the declarations with their weight.
    type Weighted<'a> = Vec<(Weight, &'a Declaration)>;
    let count = page.nodes.len();
    let mut matched: [Vec<Weighted>; 3] = std::array::from_fn(|_| vec![Vec::new(); count]);
    let mut order = 0;
    for r in rules {
        for s in &r.selectors {
            let slot = match s.pseudo {
                None => 0,
                Some("before") => 1,
                Some(_) => 2,
            };
            let weight = s.specificity();
            for (e, _) in s.matching(page).iter().enumerate().filter(|(_, m)| **m) {
                for (i, d) in r.declarations.iter().enumerate() {
                    matched[slot][e].push(((d.important, false, weight, order + i), d));
                }
            }
        }
        order += r.declarations.len();
    }
    let mut problems = Vec::new();
    let inline: Vec<Vec<Declaration>> = (0..count)
        .map(|i| match page.element(i) {
            Some(e) => match e.attr("style") {
                Some(css) => {
                    let mut found = Vec::new();
                    let d = css::parse_declarations(css, 0, &mut found);
                    check(&d, &mut found);
                    problems.extend(found.into_iter().map(|(_, k)| (e.at, k)));
                    d
                }
                None => Vec::new(),
            },
            None => Vec::new(),
        })
        .collect();
    for (e, list) in inline.iter().enumerate() {
        for (i, d) in list.iter().enumerate() {
            matched[0][e].push(((d.important, true, (0, 0, 0), i), d));
        }
    }
    let mut out: Vec<Option<Styled>> = vec![None; count];
    let mut variables: Vec<Variables> = vec![Variables::new(); count];
    let mut budget = MAX_REPLACED;
    // Parents come before their children in `nodes`.
    for i in 0..count {
        let Node::Element(e) = &page.nodes[i] else {
            continue;
        };
        let parent = e
            .parent
            .and_then(|p| out[p].as_ref().map(|s| s.own.clone()));
        let parent_style = parent.clone().unwrap_or_default();
        let inherited = e.parent.map(|p| variables[p].clone()).unwrap_or_default();
        let mut own = Style::inherit(&parent_style);
        defaults(&e.tag, &mut own);
        let vars = apply_all(
            &mut own,
            &mut matched[0][i],
            &parent_style,
            inherited,
            &mut budget,
        );
        let mut pseudo = |slot: usize| {
            let list = &mut matched[slot][i];
            if list.is_empty() {
                return None;
            }
            let mut s = Style::inherit(&own);
            apply_all(&mut s, list, &own, vars.clone(), &mut budget);
            s.content.then_some(s)
        };
        let (before, after) = (pseudo(1), pseudo(2));
        variables[i] = vars;
        out[i] = Some(Styled { own, before, after });
    }
    if budget == 0 {
        problems.push((0, Kind::TooHeavy));
    }
    page.problems.extend(problems);
    out
}

/// Applies declarations from the weakest to the strongest; returns the variables.
fn apply_all(
    style: &mut Style,
    list: &mut [(Weight, &Declaration)],
    parent: &Style,
    mut vars: Variables,
    budget: &mut usize,
) -> Variables {
    list.sort_by_key(|x| x.0);
    for (_, d) in list.iter().filter(|(_, d)| d.name.starts_with("--")) {
        vars.insert(d.name.clone(), d.value.clone());
    }
    // Other properties depend on these two (`em`, `currentcolor`).
    let first = |d: &Declaration| matches!(d.name.as_str(), "font-size" | "color");
    for early in [true, false] {
        for (_, d) in list.iter().filter(|(_, d)| first(d) == early) {
            let replaced;
            let value = if uses_variables(&d.value) {
                if *budget == 0 {
                    continue;
                }
                let mut size = 0;
                let result = substitute(&d.value, &vars, 0, &mut size);
                *budget = budget.saturating_sub(size);
                match result {
                    Some(v) => {
                        replaced = v;
                        &replaced
                    }
                    None => continue,
                }
            } else {
                &d.value
            };
            // Errors were reported by `check`; the declaration is ignored, as in a browser.
            let _ = style.apply(&d.name, value, parent);
        }
    }
    vars
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::html;

    fn style_of(source: &str) -> (Style, Vec<Kind>) {
        let mut page = html::parse(source);
        let r = rules(&mut page);
        let s = styles(&mut page, &r);
        let last = s.into_iter().flatten().next_back().expect("an element");
        (
            last.own,
            page.problems.into_iter().map(|(_, k)| k).collect(),
        )
    }

    #[test]
    fn the_strongest_rule_wins() {
        let (s, p) = style_of(
            "<style>div{width:1px;height:1px!important} .a{width:2px} #b{width:3px;height:3px} div{width:4px}</style><div class=a id=b style='height:9px'></div>",
        );
        assert_eq!(s.size, [Some(Len::px(3.0)), Some(Len::px(1.0))]);
        assert!(p.is_empty(), "{p:?}");
    }

    #[test]
    fn variables_and_inheritance() {
        let (s, _) = style_of(
            "<style>body{--c:#f00;--d:var(--c);color:var(--d);font-size:20px} b{width:2em;height:var(--no, 5px)}</style><b></b>",
        );
        assert_eq!(s.color, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(s.size, [Some(Len::px(40.0)), Some(Len::px(5.0))]);
        // A variable that doubles again and again is cut.
        let bomb: String = (1..30)
            .map(|i| format!("--v{i}:var(--v{}) var(--v{});", i - 1, i - 1))
            .collect();
        let (s, _) = style_of(&format!(
            "<style>b{{--v0:1px;{bomb}margin:var(--v29)}}</style><b></b>"
        ));
        assert_eq!(s.margin, Style::default().margin);
    }

    #[test]
    fn problems_are_reported_once() {
        let (_, p) = style_of(
            "<style>i{widht:10px;color:rouge;width:10} .none{top:0} i{filter:blur(1px)}</style><i></i><i></i>",
        );
        assert_eq!(
            p,
            [
                Kind::UnknownProperty("widht".into(), Some("width")),
                Kind::BadValue("color".into(), "rouge".into()),
                Kind::MissingUnit("width".into(), "10".into()),
                Kind::NoMatch(".none".into()),
                Kind::Unsupported("filter: blur(1px)".into()),
            ]
        );
    }
}
