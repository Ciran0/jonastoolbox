//! From the student's code to a picture, and the comparison of two pictures.

use crate::cascade::{self, Styled};
use crate::html::{self, Node, Page};
use crate::problem::{Kind, Problem};
use crate::{layout, paint};

/// Most bytes of code accepted.
pub const MAX_CODE: usize = 10_000;

/// A page read and styled.
#[derive(Debug, Clone)]
pub struct Document {
    /// Its elements.
    pub page: Page,
    /// Their styles.
    pub styles: Vec<Option<Styled>>,
    /// Names of the properties written by the student.
    pub properties: Vec<String>,
}

/// A picture of 400 × 300 pixels: red, green, blue.
pub type Picture = Vec<[u8; 3]>;

/// Reads a page and computes its styles.
pub fn read(source: &str) -> Document {
    let too_long = source.len() > MAX_CODE;
    let mut page = html::parse(if too_long { "" } else { source });
    if too_long {
        page.problems.push((0, Kind::TooHeavy));
    }
    let rules = cascade::rules(&mut page);
    let styles = cascade::styles(&mut page, &rules);
    let inline = page
        .elements()
        .filter_map(|i| page.element(i)?.attr("style"));
    let properties = rules
        .iter()
        .flat_map(|r| r.declarations.iter().map(|d| d.name.clone()))
        .chain(inline.flat_map(|s| {
            s.split(';')
                .filter_map(|d| d.split_once(':'))
                .map(|(n, _)| n.trim().to_ascii_lowercase())
        }))
        .collect();
    Document {
        page,
        styles,
        properties,
    }
}

impl Document {
    /// Draws the page. `None`: too heavy.
    pub fn draw(&self) -> Option<Picture> {
        let mut boxes = layout::boxes(&self.page, &self.styles);
        if !layout::place(&mut boxes) {
            return None;
        }
        paint::paint(&boxes)
    }

    /// What is wrong or surprising, by line. Remarks about what the corrector does not
    /// draw are given only for `drawing`s.
    pub fn problems(&self, source: &str, drawing: bool) -> Vec<Problem> {
        let mut found = self.page.problems.clone();
        if drawing {
            for n in &self.page.nodes {
                if matches!(n, Node::Text(t) if !t.trim().is_empty()) {
                    found.push((0, Kind::TextIgnored));
                    break;
                }
            }
            for i in self.page.elements() {
                let Some(e) = self.page.element(i) else {
                    continue;
                };
                if matches!(
                    e.tag.as_str(),
                    "img"
                        | "input"
                        | "button"
                        | "hr"
                        | "select"
                        | "textarea"
                        | "table"
                        | "video"
                        | "svg"
                        | "canvas"
                        | "iframe"
                        | "progress"
                        | "meter"
                        | "fieldset"
                ) {
                    found.push((e.at, Kind::Unsupported(format!("<{}>", e.tag))));
                }
            }
        }
        let mut out: Vec<Problem> = found
            .into_iter()
            .map(|(at, kind)| Problem {
                line: 1 + source.bytes().take(at).filter(|b| *b == b'\n').count(),
                kind,
            })
            .filter(|p| drawing || !matches!(p.kind, Kind::Unsupported(_)))
            .collect();
        out.sort_by_key(|p| p.line);
        out.dedup();
        out.truncate(12);
        out
    }
}

/// The colour covering most of a picture.
fn main_color(p: &Picture) -> [u8; 3] {
    let mut counts = std::collections::BTreeMap::new();
    for c in p {
        *counts.entry(*c).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .map_or([255; 3], |(c, _)| c)
}

fn same(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 8)
}

/// How much of the shapes is right, from 0 to 1. The background of the model does not
/// count where the student left it as it is: an empty drawing is worth nothing.
pub fn similarity(drawn: &Picture, model: &Picture) -> f32 {
    let background = main_color(model);
    let (mut looked, mut wrong) = (0u32, 0u32);
    for (d, m) in drawn.iter().zip(model) {
        let ok = same(*d, *m);
        if !ok || !same(*m, background) {
            looked += 1;
            wrong += u32::from(!ok);
        }
    }
    if looked == 0 {
        1.0
    } else {
        1.0 - wrong as f32 / looked as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn draw(source: &str) -> Picture {
        let d = read(source);
        let p = d.problems(source, true);
        assert!(p.is_empty(), "{source}: {p:?}");
        d.draw().expect("drawn")
    }

    fn at(p: &Picture, x: usize, y: usize) -> u32 {
        let [r, g, b] = p[y * 400 + x];
        u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
    }

    #[test]
    fn flow_margins_and_background() {
        let p = draw(
            "<style>body{background:#123} div{width:100px;height:50px;background:#f00}</style><div></div><div></div>",
        );
        assert_eq!(at(&p, 7, 20), 0x112233);
        assert_eq!(at(&p, 8, 8), 0xff0000);
        assert_eq!(at(&p, 107, 107), 0xff0000);
        assert_eq!(at(&p, 108, 50), 0x112233);
        assert_eq!(at(&p, 50, 108), 0x112233);
    }

    #[test]
    fn centred_in_four_ways() {
        for css in [
            "body{margin:0;display:flex;justify-content:center;align-items:center;height:100vh} div{width:100px;height:100px;background:red}",
            "body{margin:0;display:grid;place-items:center;height:300px} div{width:100px;height:100px;background:red}",
            "div{position:absolute;top:50%;left:50%;transform:translate(-50%,-50%);width:100px;height:100px;background:red}",
            "div{position:absolute;top:calc(50% - 50px);left:calc(50% - 50px);width:100px;height:100px;background:red}",
            "div{position:fixed;inset:0;margin:auto;width:100px;height:100px;background:red}",
            "body{margin:100px 0} div{margin:0 auto;width:100px;height:100px;background:red}",
        ] {
            let p = draw(&format!("<div></div><style>{css}</style>"));
            let red = p.iter().filter(|c| **c == [255, 0, 0]).count();
            assert_eq!(red, 10_000, "{css}");
            assert_eq!(
                (at(&p, 150, 100), at(&p, 249, 199)),
                (0xff0000, 0xff0000),
                "{css}"
            );
        }
    }

    #[test]
    fn circles_triangles_and_rings() {
        let base = "position:absolute;left:100px;top:50px;";
        let circle = draw(&format!(
            "<p style='{base}width:100px;height:100px;margin:0;border-radius:50%;background:#000'></p>"
        ));
        let black = circle.iter().filter(|c| c[0] < 128).count() as f32;
        assert!((black - 7854.0).abs() < 60.0, "{black}");
        let triangle = draw(&format!(
            "<i style='{base}border:50px solid transparent;border-bottom-color:#00f'></i>"
        ));
        assert_eq!(at(&triangle, 150, 140), 0x0000ff);
        assert_eq!(at(&triangle, 150, 90), 0xffffff);
        assert_eq!(at(&triangle, 105, 110), 0xffffff);
        let ring = draw(&format!(
            "<b style='{base}width:60px;height:60px;border:20px solid red;border-radius:50%'></b>"
        ));
        assert_eq!(
            (at(&ring, 150, 60), at(&ring, 150, 100)),
            (0xff0000, 0xffffff)
        );
        let clip = draw(&format!(
            "<a style='{base}width:100px;height:100px;background:red;clip-path:polygon(0 0,100% 0,0 100%)'></a>"
        ));
        assert_eq!(
            (at(&clip, 110, 60), at(&clip, 190, 140)),
            (0xff0000, 0xffffff)
        );
    }

    #[test]
    fn order_opacity_and_overflow() {
        let p = draw(
            "<style>*{margin:0} div{position:absolute;width:50px;height:50px} .a{background:red;z-index:2} .b{background:blue}</style><div class=a></div><div class=b></div>",
        );
        assert_eq!(at(&p, 10, 10), 0xff0000);
        let p = draw(
            "<style>*{margin:0} div{width:50px;height:50px;background:#000;opacity:.5}</style><div></div>",
        );
        assert_eq!(at(&p, 10, 10), 0x808080);
        let p = draw(
            "<style>*{margin:0} div{width:50px;height:50px;overflow:hidden;border-radius:50%} p{width:200px;height:200px;background:#000}</style><div><p></p></div>",
        );
        assert_eq!(
            (at(&p, 25, 25), at(&p, 1, 1), at(&p, 60, 25)),
            (0, 0xffffff, 0xffffff)
        );
    }

    #[test]
    fn gradients_and_shadows() {
        let p = draw(
            "<body style='margin:0;height:300px;background:linear-gradient(90deg,red 50%,blue 0)'>",
        );
        assert_eq!((at(&p, 199, 9), at(&p, 200, 9)), (0xff0000, 0x0000ff));
        let p = draw("<body style='background:conic-gradient(red 25%,blue 0);height:284px'>");
        assert_eq!((at(&p, 300, 50), at(&p, 300, 250)), (0xff0000, 0x0000ff));
        let p =
            draw("<body style='height:284px;background:radial-gradient(circle,red 50px,blue 0)'>");
        assert_eq!((at(&p, 200, 110), at(&p, 200, 90)), (0xff0000, 0x0000ff));
        let p = draw(
            "<p style='position:absolute;top:0;left:0;margin:0;width:50px;height:50px;box-shadow:100px 0 red,0 100px 10px #000'></p>",
        );
        assert_eq!((at(&p, 110, 10), at(&p, 25, 25)), (0xff0000, 0xffffff));
        assert!(at(&p, 25, 125) < 0x050505 && (100..160).contains(&p[100 * 400 + 25][0]));
        let p = draw(
            "<p style='position:absolute;top:0;left:0;margin:0;width:40px;height:40px;background:#000 linear-gradient(red,red) 0 0/20px 20px no-repeat'></p>",
        );
        assert_eq!((at(&p, 5, 5), at(&p, 25, 5)), (0xff0000, 0));
    }

    #[test]
    fn similarity_ignores_the_untouched_background() {
        let model = draw(
            "<style>body{background:#123;margin:0} p{margin:0;width:100px;height:100px;background:red}</style><p></p>",
        );
        let empty = draw("<style>body{background:#123}</style>");
        let half = draw(
            "<style>body{background:#123;margin:0} p{margin:0;width:50px;height:100px;background:red}</style><p></p>",
        );
        assert_eq!(similarity(&model, &model), 1.0);
        assert_eq!(similarity(&empty, &model), 0.0);
        assert_eq!(similarity(&half, &model), 0.5);
        assert!(similarity(&draw(""), &model) < 0.01);
    }

    #[test]
    fn heavy_pages_are_abandoned_quickly() {
        let shadows = vec!["0 0 300px 200px red"; 450].join(",");
        let pages = [
            format!("<p style='box-shadow:{shadows}'></p>"),
            "<div style='display:flex;padding:1px'>".repeat(250),
            format!(
                "<style>{}</style>{}",
                "i~i~i~i{top:0}".repeat(300),
                "<i></i>".repeat(700)
            ),
            "<b style='opacity:.9;display:grid'>".repeat(270),
            "<a style=background:conic-gradient(red,blue);display:block;height:300px>".repeat(130),
        ];
        for s in pages {
            let start = std::time::Instant::now();
            let _ = read(&s).draw();
            // Generous: tests run without optimization on busy machines.
            assert!(
                start.elapsed().as_secs() < 60,
                "{:?} {}",
                start.elapsed(),
                &s[..40]
            );
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(150))]
        #[test]
        fn any_code_is_survived(pieces in proptest::collection::vec(0usize..64, 0..60), noise in ".{0,20}") {
            const P: [&str; 64] = [
                "<div>", "</div>", "<p class=a>", "<style>", "</style>", "{", "}", ";", ":", "div", ".a", "#b", "*",
                "width", "height", "100px", "-50%", "1e9px", "calc(", ")", "50% - 10px", "position:absolute;", "display:flex;",
                "display:grid;", "transform:rotate(45deg);", "scale(0)", "clip-path:circle();", "border:10px solid red;", "margin:auto;",
                "background:", "linear-gradient(", "red", ",", "blue", "box-shadow:", "0 0 10px", "<", ">", "\"", "'", "é", "/*", "*/", "@media",
                "::before", "content:'';", "z-index:-1;", "opacity:.5;", "var(--x)", "--x:1px;", "flex:1;", "inset:0;", "overflow:hidden;",
                "border-radius:50%;", "aspect-ratio:1;", "grid-template-columns:repeat(3,1fr);", "padding:10%;", "<style>div{", "}</style><div>",
                "style='", "float:left;", "position:fixed;", "display:inline-block;", "position:relative;",
            ];
            let s: String = pieces.iter().map(|i| P[*i]).chain([noise.as_str()]).collect();
            let d = read(&s);
            d.problems(&s, true);
            if let Some(p) = d.draw() {
                prop_assert_eq!(p.len(), 120_000);
            }
        }
    }
}
