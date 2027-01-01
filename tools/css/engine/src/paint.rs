//! Draws the boxes.
//!
//! Each shape is a question, "is this point inside?", asked at a few points of each pixel:
//! simple, and the same result in the browser and on the server. The work is counted, so
//! that a page made to be slow is abandoned.

use crate::color::Color;
use crate::layout::{Box, Rect, borders, transformed};
use crate::style::{
    BgSize, ClipPath, Gradient, HEIGHT, Layer, Len, Position, RadialSize, Shadow, Shape, Style,
    Transform, WIDTH,
};
use std::cell::Cell;
use std::f32::consts::{PI, SQRT_2, TAU};

const W: usize = WIDTH as usize;
const H: usize = HEIGHT as usize;

/// Most work for one page, in points looked at.
const BUDGET: i64 = 60_000_000;

/// An affine transformation: x' = a·x + c·y + e, y' = b·x + d·y + f.
#[derive(Debug, Clone, Copy)]
struct Mat([f32; 6]);

impl Mat {
    const ID: Mat = Mat([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    fn then(self, n: Mat) -> Mat {
        let ([a, b, c, d, e, f], m) = (self.0, n.0);
        Mat([
            a * m[0] + c * m[1],
            b * m[0] + d * m[1],
            a * m[2] + c * m[3],
            b * m[2] + d * m[3],
            a * m[4] + c * m[5] + e,
            b * m[4] + d * m[5] + f,
        ])
    }

    fn apply(&self, x: f32, y: f32) -> (f32, f32) {
        let [a, b, c, d, e, f] = self.0;
        (a * x + c * y + e, b * x + d * y + f)
    }

    fn inverse(&self) -> Option<Mat> {
        let [a, b, c, d, e, f] = self.0;
        let det = a * d - b * c;
        let m = Mat([
            d / det,
            -b / det,
            -c / det,
            a / det,
            (c * f - d * e) / det,
            (b * e - a * f) / det,
        ]);
        (det.abs() > 1e-9 && m.0.iter().all(|v| v.is_finite())).then_some(m)
    }
}

/// A rectangle with round corners (horizontal and vertical radii, from the top left).
#[derive(Debug, Clone, Copy)]
struct Round {
    r: Rect,
    radii: [[f32; 2]; 4],
}

impl Round {
    fn contains(&self, x: f32, y: f32) -> bool {
        let (x, y) = (x - self.r.x, y - self.r.y);
        if x < 0.0 || y < 0.0 || x >= self.r.w || y >= self.r.h {
            return false;
        }
        for (i, [rx, ry]) in self.radii.iter().enumerate() {
            if *rx <= 0.0 || *ry <= 0.0 {
                continue;
            }
            let dx = if i == 0 || i == 3 {
                rx - x
            } else {
                x - (self.r.w - rx)
            };
            let dy = if i < 2 { ry - y } else { y - (self.r.h - ry) };
            if dx > 0.0 && dy > 0.0 && (dx / rx).powi(2) + (dy / ry).powi(2) > 1.0 {
                return false;
            }
        }
        true
    }

    /// The same shape, smaller by these widths (top, right, bottom, left).
    fn inside(&self, b: [f32; 4]) -> Round {
        let r = self.radii;
        let less = |v: [f32; 2], x: f32, y: f32| [(v[0] - x).max(0.0), (v[1] - y).max(0.0)];
        Round {
            r: Rect {
                x: self.r.x + b[3],
                y: self.r.y + b[0],
                w: (self.r.w - b[1] - b[3]).max(0.0),
                h: (self.r.h - b[0] - b[2]).max(0.0),
            },
            radii: [
                less(r[0], b[3], b[0]),
                less(r[1], b[1], b[0]),
                less(r[2], b[1], b[2]),
                less(r[3], b[3], b[2]),
            ],
        }
    }

    /// The same shape, grown by `d` on each side (shrunk if negative).
    fn grown(&self, d: f32) -> Round {
        if d <= 0.0 {
            return self.inside([-d; 4]);
        }
        // The rule of CSS: nearly square corners stay nearly square, circles stay circles.
        let more = |[a, b]: [f32; 2]| {
            let side = |r: f32, size: f32| if size > 0.0 { 2.0 * r / size } else { 0.0 };
            let coverage = side(a, self.r.w).min(side(b, self.r.h));
            [a, b].map(|r| {
                if r >= d || coverage >= 1.0 {
                    r + d
                } else {
                    r + d * (1.0 - (1.0 - r / d).powi(3) * (1.0 - coverage.powi(3)))
                }
            })
        };
        Round {
            r: grow(self.r, d),
            radii: self.radii.map(more),
        }
    }
}

fn grow(r: Rect, d: f32) -> Rect {
    Rect {
        x: r.x - d,
        y: r.y - d,
        w: r.w + 2.0 * d,
        h: r.h + 2.0 * d,
    }
}

/// An area outside which nothing is drawn.
#[derive(Debug, Clone)]
struct Clip {
    inverse: Mat,
    area: Area,
}

#[derive(Debug, Clone)]
enum Area {
    Round(Round),
    Ellipse([f32; 4]),
    Polygon(Vec<(f32, f32)>),
}

impl Clip {
    fn contains(&self, x: f32, y: f32) -> bool {
        let (x, y) = self.inverse.apply(x, y);
        match &self.area {
            Area::Round(r) => r.contains(x, y),
            Area::Ellipse([cx, cy, rx, ry]) => {
                *rx > 0.0 && *ry > 0.0 && ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0
            }
            Area::Polygon(p) => {
                let mut winding = 0;
                for (i, a) in p.iter().enumerate() {
                    let b = p[(i + 1) % p.len()];
                    let side = (b.0 - a.0) * (y - a.1) - (x - a.0) * (b.1 - a.1);
                    if a.1 <= y && b.1 > y && side > 0.0 {
                        winding += 1;
                    } else if a.1 > y && b.1 <= y && side < 0.0 {
                        winding -= 1;
                    }
                }
                winding != 0
            }
        }
    }
}

/// Colours multiplied by their opacity.
type Pixels = Vec<[f32; 4]>;

fn premultiplied(c: Color) -> [f32; 4] {
    [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]]
}

fn close(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.03)
}

/// What a shape is filled with.
enum Fill<'a> {
    Plain([f32; 4]),
    /// Changes slowly: one look per pixel.
    Smooth(&'a dyn Fn(f32, f32) -> [f32; 4]),
    /// May change suddenly.
    Sharp(&'a dyn Fn(f32, f32) -> [f32; 4]),
}

struct Painter<'a> {
    boxes: &'a [Box],
    matrices: Vec<Option<(Mat, Mat)>>,
    clips: Vec<Clip>,
    /// For each box, the clips (indices) that apply to it.
    clipped: Vec<Vec<usize>>,
    budget: Cell<i64>,
}

/// Draws a page on white. `None`: too much work.
pub fn paint(boxes: &[Box]) -> Option<Vec<[u8; 3]>> {
    let mut p = Painter {
        boxes,
        matrices: Vec::new(),
        clips: Vec::new(),
        clipped: Vec::new(),
        budget: Cell::new(BUDGET),
    };
    p.prepare();
    let mut out: Pixels = vec![[1.0; 4]; W * H];
    p.canvas(&mut out);
    p.context(1, &mut out);
    (p.budget.get() > 0).then(|| {
        out.iter()
            .map(|c| [c[0], c[1], c[2]].map(|v| (v * 255.0).round().clamp(0.0, 255.0) as u8))
            .collect()
    })
}

/// The box as drawn: on whole pixels.
fn snapped(r: Rect) -> Rect {
    let (x, y) = (r.x.round(), r.y.round());
    Rect {
        x,
        y,
        w: (r.x + r.w).round() - x,
        h: (r.y + r.h).round() - y,
    }
}

fn outline_of(s: &Style, r: Rect) -> Round {
    let mut radii = s
        .radius
        .map(|[a, b]| [a.of(r.w).max(0.0), b.of(r.h).max(0.0)]);
    // Radii that do not fit are all reduced together.
    let share = [
        (r.w, radii[0][0] + radii[1][0]),
        (r.w, radii[3][0] + radii[2][0]),
        (r.h, radii[0][1] + radii[3][1]),
        (r.h, radii[1][1] + radii[2][1]),
    ]
    .iter()
    .map(|(side, sum)| if *sum > *side { side / sum } else { 1.0 })
    .fold(1.0, f32::min);
    for v in radii.iter_mut().flatten() {
        *v *= share;
    }
    Round { r, radii }
}

fn is_root(i: usize) -> bool {
    // The window, `html` and `body`.
    i <= 2
}

/// Whether a box is drawn as a whole, with everything in it.
fn isolated(b: &Box) -> bool {
    let s = &b.style;
    s.opacity < 1.0
        || transformed(s)
        || s.clip_path.is_some()
        || matches!(s.position, Position::Fixed | Position::Sticky)
        || (s.z_index.is_some() && (b.item || s.position != Position::Static))
}

impl Painter<'_> {
    /// Computes the transformation and the clips of every box. A parent comes before its
    /// children.
    fn prepare(&mut self) {
        let mut forward = Vec::new();
        let mut for_children: Vec<Vec<usize>> = Vec::new();
        let mut shapes: Vec<Vec<usize>> = Vec::new();
        for (i, b) in self.boxes.iter().enumerate() {
            let parent = b.parent.unwrap_or(0);
            let (s, r) = (&b.style, snapped(b.rect));
            let mut m = if i == 0 { Mat::ID } else { forward[parent] };
            if transformed(s) {
                let (ox, oy) = (r.x + s.origin[0].of(r.w), r.y + s.origin[1].of(r.h));
                m = m.then(Mat([1.0, 0.0, 0.0, 1.0, ox, oy]));
                for t in [&s.translate, &s.rotate, &s.scale]
                    .into_iter()
                    .flatten()
                    .chain(&s.transform)
                {
                    m = m.then(match *t {
                        Transform::Translate(x, y) => {
                            Mat([1.0, 0.0, 0.0, 1.0, x.of(r.w), y.of(r.h)])
                        }
                        Transform::Rotate(a) => {
                            Mat([a.cos(), a.sin(), -a.sin(), a.cos(), 0.0, 0.0])
                        }
                        Transform::Scale(x, y) => Mat([x, 0.0, 0.0, y, 0.0, 0.0]),
                        Transform::Skew(x, y) => Mat([1.0, y.tan(), x.tan(), 1.0, 0.0, 0.0]),
                        Transform::Matrix(v) => Mat(v),
                    });
                }
                m = m.then(Mat([1.0, 0.0, 0.0, 1.0, -ox, -oy]));
            }
            let inverse = m.inverse();
            // `overflow` follows the containing box, `clip-path` the parent.
            let overflow = if i == 0 {
                Vec::new()
            } else {
                for_children[b.container].clone()
            };
            let mut shape = if i == 0 {
                Vec::new()
            } else {
                shapes[parent].clone()
            };
            if let (Some(path), Some(inverse)) = (&s.clip_path, inverse) {
                shape.push(self.clips.len());
                self.clips.push(Clip {
                    inverse,
                    area: clip_area(path, r),
                });
            }
            self.clipped
                .push(overflow.iter().chain(&shape).copied().collect());
            let mut inner = overflow;
            if s.clip
                && !is_root(i)
                && let Some(inverse) = inverse
            {
                inner.push(self.clips.len());
                self.clips.push(Clip {
                    inverse,
                    area: Area::Round(outline_of(s, r).inside(borders(s))),
                });
            }
            shapes.push(shape);
            for_children.push(inner);
            forward.push(m);
            self.matrices.push(inverse.map(|inv| (m, inv)));
        }
    }

    /// Fills the points of `bounds` (in the box's own coordinates) that are `inside`.
    fn fill(
        &self,
        out: &mut Pixels,
        i: usize,
        bounds: Rect,
        inside: &dyn Fn(f32, f32) -> bool,
        fill: &Fill,
        cost: i64,
    ) {
        let Some((m, inverse)) = &self.matrices[i] else {
            return;
        };
        let corners = [
            m.apply(bounds.x, bounds.y),
            m.apply(bounds.x + bounds.w, bounds.y),
            m.apply(bounds.x, bounds.y + bounds.h),
            m.apply(bounds.x + bounds.w, bounds.y + bounds.h),
        ];
        let range = |f: fn(&(f32, f32)) -> f32, max: usize| {
            let low = corners.iter().map(f).fold(f32::INFINITY, f32::min);
            let high = corners.iter().map(f).fold(f32::NEG_INFINITY, f32::max);
            // `as` stops at 0 and at the largest number.
            (low.floor() as usize).min(max)..(high.ceil() as usize).min(max)
        };
        let (xs, ys) = (range(|c| c.0, W), range(|c| c.1, H));
        let clips: Vec<&Clip> = self.clipped[i].iter().map(|c| &self.clips[*c]).collect();
        let work = (xs.len() * ys.len()) as i64 * (5 + cost + 5 * clips.len() as i64);
        self.budget.set(self.budget.get() - work);
        if self.budget.get() <= 0 {
            return;
        }
        let at = |x: f32, y: f32| -> Option<(f32, f32)> {
            let p = inverse.apply(x, y);
            (inside(p.0, p.1) && clips.iter().all(|c| c.contains(x, y))).then_some(p)
        };
        for py in ys {
            for px in xs.clone() {
                let (x, y) = (px as f32, py as f32);
                let probes = [
                    at(x + 0.5, y + 0.5),
                    at(x + 0.02, y + 0.02),
                    at(x + 0.98, y + 0.02),
                    at(x + 0.02, y + 0.98),
                    at(x + 0.98, y + 0.98),
                ];
                let hits = probes.iter().flatten().count();
                if hits == 0 {
                    continue;
                }
                let samples = || {
                    (0..16).filter_map(|k| {
                        at(
                            x + (k % 4) as f32 * 0.25 + 0.125,
                            y + (k / 4) as f32 * 0.25 + 0.125,
                        )
                    })
                };
                let whole = hits == probes.len();
                let share = || {
                    if whole {
                        1.0
                    } else {
                        samples().count() as f32 / 16.0
                    }
                };
                let color = match fill {
                    Fill::Plain(c) => c.map(|v| v * share()),
                    Fill::Smooth(f) => {
                        let (lx, ly) = inverse.apply(x + 0.5, y + 0.5);
                        let s = share();
                        f(lx, ly).map(|v| v * s)
                    }
                    Fill::Sharp(f) => {
                        let mut seen = probes.iter().flatten().map(|p| f(p.0, p.1));
                        let first = seen.next().unwrap_or_default();
                        if whole && seen.all(|c| close(c, first)) {
                            first
                        } else {
                            let mut sum = [0.0; 4];
                            for p in samples() {
                                for (s, v) in sum.iter_mut().zip(f(p.0, p.1)) {
                                    *s += v / 16.0;
                                }
                            }
                            sum
                        }
                    }
                };
                blend(&mut out[py * W + px], color);
            }
        }
    }

    /// The background of the page: that of `html`, otherwise that of `body`.
    fn canvas(&self, out: &mut Pixels) {
        let filled = |i: &usize| {
            self.boxes.get(*i).is_some_and(|b| {
                b.style.background[3] > 0.0 || b.style.layers.iter().any(|l| l.image.is_some())
            })
        };
        let Some(i) = [1, 2].into_iter().find(filled) else {
            return;
        };
        let all = Rect {
            x: 0.0,
            y: 0.0,
            w: WIDTH,
            h: HEIGHT,
        };
        let s = &self.boxes[i].style;
        let origin = snapped(self.boxes[1].rect);
        self.background(out, 0, s, all, origin, &|_, _| true);
    }

    fn background(
        &self,
        out: &mut Pixels,
        i: usize,
        s: &Style,
        bounds: Rect,
        origin: Rect,
        inside: &dyn Fn(f32, f32) -> bool,
    ) {
        if s.background[3] > 0.0 {
            let c = premultiplied(s.background);
            self.fill(out, i, bounds, inside, &Fill::Plain(c), 0);
        }
        for l in s.layers.iter().rev() {
            let Some(g) = &l.image else { continue };
            let Some(tile) = Tile::new(l, g, origin) else {
                continue;
            };
            let covered = |x: f32, y: f32| inside(x, y) && tile.contains(x, y);
            let color = |x: f32, y: f32| tile.color(x, y);
            let cost = 4 + g.stops.len() as i64;
            self.fill(out, i, bounds, &covered, &Fill::Sharp(&color), 5 * cost);
        }
    }

    /// Draws a box without its children.
    fn own(&self, i: usize, out: &mut Pixels) {
        let b = &self.boxes[i];
        let s = &b.style;
        if !s.visible || i == 0 {
            return;
        }
        let shape = outline_of(s, snapped(b.rect));
        let widths = borders(s);
        let padding = shape.inside(widths);
        for shadow in s.shadows.iter().rev().filter(|x| !x.inset) {
            self.shadow(out, i, shadow, &shape);
        }
        if !(is_root(i) && self.is_canvas(i)) {
            self.background(out, i, s, shape.r, padding.r, &|x, y| shape.contains(x, y));
        }
        for shadow in s.shadows.iter().rev().filter(|x| x.inset) {
            self.shadow(out, i, shadow, &padding);
        }
        if widths.iter().any(|w| *w > 0.0) {
            let colors = s.border_color.map(|c| premultiplied(c.unwrap_or(s.color)));
            let on_border = |x: f32, y: f32| shape.contains(x, y) && !padding.contains(x, y);
            let r = shape.r;
            // The side is the one whose slanted edge comes first.
            let side = |x: f32, y: f32| {
                let d = [y - r.y, r.x + r.w - x, r.y + r.h - y, x - r.x];
                let share = |k: usize| {
                    if widths[k] > 0.0 {
                        d[k] / widths[k]
                    } else {
                        f32::INFINITY
                    }
                };
                let best = (0..4).min_by(|a, b| share(*a).total_cmp(&share(*b)));
                colors[best.unwrap_or(0)]
            };
            let fill = if colors.iter().all(|c| *c == colors[0]) {
                Fill::Plain(colors[0])
            } else {
                Fill::Sharp(&side)
            };
            self.fill(out, i, r, &on_border, &fill, 5);
        }
        if let Some((w, c)) = s.outline {
            let inner = shape.grown(s.outline_offset);
            let outer = inner.grown(w);
            let on = |x: f32, y: f32| outer.contains(x, y) && !inner.contains(x, y);
            let c = premultiplied(c.unwrap_or(s.color));
            self.fill(out, i, outer.r, &on, &Fill::Plain(c), 0);
        }
    }

    /// Whether the background of this box was drawn on the whole page.
    fn is_canvas(&self, i: usize) -> bool {
        let html = &self.boxes[1].style;
        i == 1 || (html.background[3] == 0.0 && html.layers.iter().all(|l| l.image.is_none()))
    }

    fn shadow(&self, out: &mut Pixels, i: usize, s: &Shadow, edge: &Round) {
        let c = premultiplied(s.color);
        let mut shape = edge.grown(if s.inset { -s.spread } else { s.spread });
        shape.r.x += s.x;
        shape.r.y += s.y;
        let allowed = |x: f32, y: f32| edge.contains(x, y) == s.inset;
        if s.blur < 0.5 {
            let on = |x: f32, y: f32| allowed(x, y) && shape.contains(x, y) != s.inset;
            let bounds = if s.inset { edge.r } else { shape.r };
            self.fill(out, i, bounds, &on, &Fill::Plain(c), 0);
            return;
        }
        let sigma = s.blur / 2.0;
        let bounds = if s.inset {
            edge.r
        } else {
            grow(shape.r, sigma * 3.0)
        };
        let color = |x: f32, y: f32| {
            let v = blurred(&shape, sigma, x, y);
            let v = if s.inset { 1.0 - v } else { v };
            c.map(|p| p * v)
        };
        self.fill(out, i, bounds, &allowed, &Fill::Smooth(&color), 40);
    }

    /// Draws a box and everything in it, in the order of CSS: what has a negative
    /// `z-index`, the normal flow, then the positioned boxes by `z-index`.
    fn context(&self, i: usize, out: &mut Pixels) {
        if self.budget.get() <= 0 {
            return;
        }
        let opacity = self.boxes[i].style.opacity;
        if opacity < 1.0 {
            self.budget.set(self.budget.get() - 10 * (W * H) as i64);
            let mut layer: Pixels = vec![[0.0; 4]; W * H];
            self.content(i, &mut layer);
            for (p, c) in out.iter_mut().zip(layer) {
                blend(p, c.map(|v| v * opacity));
            }
        } else {
            self.content(i, out);
        }
    }

    fn content(&self, i: usize, out: &mut Pixels) {
        let (mut flow, mut layers) = (Vec::new(), Vec::new());
        self.sort(i, &mut flow, &mut layers);
        layers.sort_by_key(|(z, _)| *z);
        self.own(i, out);
        for (_, b) in layers.iter().filter(|(z, _)| *z < 0) {
            self.layer(*b, out);
        }
        for b in flow {
            self.own(b, out);
        }
        for (_, b) in layers.iter().filter(|(z, _)| *z >= 0) {
            self.layer(*b, out);
        }
    }

    fn layer(&self, i: usize, out: &mut Pixels) {
        if isolated(&self.boxes[i]) {
            self.context(i, out);
        } else {
            self.own(i, out);
            let mut flow = Vec::new();
            self.sort(i, &mut flow, &mut Vec::new());
            for b in flow {
                self.own(b, out);
            }
        }
    }

    /// Sorts what is in a box: normal flow on one side, boxes drawn later on the other.
    fn sort(&self, i: usize, flow: &mut Vec<usize>, layers: &mut Vec<(i32, usize)>) {
        for c in &self.boxes[i].children {
            let b = &self.boxes[*c];
            if isolated(b) {
                layers.push((b.style.z_index.unwrap_or(0), *c));
            } else if b.style.position != Position::Static {
                layers.push((0, *c));
                self.sort(*c, &mut Vec::new(), layers);
            } else {
                flow.push(*c);
                self.sort(*c, flow, layers);
            }
        }
    }
}

fn blend(p: &mut [f32; 4], c: [f32; 4]) {
    for (p, c4) in p.iter_mut().zip(c) {
        *p = c4 + *p * (1.0 - c[3]);
    }
}

fn clip_area(path: &ClipPath, r: Rect) -> Area {
    let point = |p: &[Len; 2]| (r.x + p[0].of(r.w), r.y + p[1].of(r.h));
    match path {
        ClipPath::Ellipse { radius, circle, at } => {
            let (cx, cy) = point(at);
            let near =
                |c: f32, start: f32, size: f32| (c - start).abs().min((start + size - c).abs());
            let sides = [near(cx, r.x, r.w), near(cy, r.y, r.h)];
            let mut radii = sides;
            for k in 0..2 {
                let reference = if *circle {
                    ((r.w * r.w + r.h * r.h) / 2.0).sqrt()
                } else {
                    [r.w, r.h][k]
                };
                radii[k] = match radius[k] {
                    Some(l) => l.of(reference),
                    None if *circle => sides[0].min(sides[1]),
                    None => sides[k],
                };
            }
            Area::Ellipse([cx, cy, radii[0], radii[1]])
        }
        ClipPath::Polygon(points) => Area::Polygon(points.iter().map(point).collect()),
        ClipPath::Inset(sides, radius) => {
            let whole = Round {
                r,
                radii: [[0.0; 2]; 4],
            };
            let d = [
                sides[0].of(r.h),
                sides[1].of(r.w),
                sides[2].of(r.h),
                sides[3].of(r.w),
            ];
            let style = Style {
                radius: [[*radius; 2]; 4],
                ..Style::default()
            };
            Area::Round(outline_of(&style, whole.inside(d).r))
        }
    }
}

/// Share of a blurred shape at a point, from 0 to 1.
fn blurred(shape: &Round, sigma: f32, x: f32, y: f32) -> f32 {
    let r = shape.r;
    if r.w <= 0.0 || r.h <= 0.0 {
        return 0.0;
    }
    let between = |p: f32, low: f32, high: f32| {
        (erf((high - p) / (sigma * SQRT_2)) - erf((low - p) / (sigma * SQRT_2))) / 2.0
    };
    if shape.radii.iter().flatten().all(|v| *v <= 0.0) {
        return between(x, r.x, r.x + r.w) * between(y, r.y, r.y + r.h);
    }
    // Row by row: the width of the shape changes along the corners.
    let (low, high) = ((y - 3.0 * sigma).max(r.y), (y + 3.0 * sigma).min(r.y + r.h));
    if high <= low {
        return 0.0;
    }
    let rows = 12;
    let step = (high - low) / rows as f32;
    let cut = |corner: usize, d: f32| {
        let [rx, ry] = shape.radii[corner];
        if ry <= 0.0 || d >= ry {
            0.0
        } else {
            rx * (1.0 - (1.0 - ((ry - d) / ry).powi(2)).max(0.0).sqrt())
        }
    };
    (0..rows)
        .map(|k| {
            let row = low + (k as f32 + 0.5) * step;
            let (top, bottom) = (row - r.y, r.y + r.h - row);
            let left = r.x + cut(0, top).max(cut(3, bottom));
            let right = r.x + r.w - cut(1, top).max(cut(2, bottom));
            if right <= left {
                return 0.0;
            }
            between(row, 0.0, 0.0)
                + between(x, left, right) * between(y, row - step / 2.0, row + step / 2.0)
        })
        .sum()
}

fn erf(x: f32) -> f32 {
    let t = 1.0
        / (1.0
            + 0.278_393 * x.abs()
            + 0.230_389 * x * x
            + 0.000_972 * x.abs().powi(3)
            + 0.078_108 * x.powi(4));
    let v = 1.0 - t.powi(4);
    if x < 0.0 { -v } else { v }
}

/// A background image in place.
struct Tile {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    repeat: [bool; 2],
    ramp: Ramp,
    /// What gives the position along the colours.
    line: Along,
}

enum Along {
    /// Direction and centre.
    Line(f32, f32, f32, f32, f32),
    /// Centre and radii.
    Ellipse(f32, f32, f32, f32),
    /// Starting angle and centre.
    Turn(f32, f32, f32),
}

impl Tile {
    fn new(l: &Layer, g: &Gradient, area: Rect) -> Option<Tile> {
        let (w, h) = match l.size {
            BgSize::Auto => (area.w, area.h),
            BgSize::Exact(w, h) => (
                w.map_or(area.w, |w| w.of(area.w)),
                h.map_or(area.h, |h| h.of(area.h)),
            ),
        };
        if w < 0.1 || h < 0.1 {
            return None;
        }
        let (x, y) = (
            area.x + l.position[0].of(area.w - w),
            area.y + l.position[1].of(area.h - h),
        );
        let centre = |at: [Len; 2]| (at[0].of(w), at[1].of(h));
        let (line, length) = match g.shape {
            Shape::Linear(a) => line_at(a, w, h),
            Shape::Corner(sx, sy) => line_at(f32::atan2(sx * h, -sy * w), w, h),
            Shape::Radial { circle, size, at } => {
                let (cx, cy) = centre(at);
                let (dx, dy) = ([cx.abs(), (w - cx).abs()], [cy.abs(), (h - cy).abs()]);
                let low = |v: [f32; 2]| v[0].min(v[1]);
                let high = |v: [f32; 2]| v[0].max(v[1]);
                let corner = |rx: f32, ry: f32| {
                    if circle {
                        let r = (rx * rx + ry * ry).sqrt();
                        (r, r)
                    } else {
                        (rx * SQRT_2, ry * SQRT_2)
                    }
                };
                let (rx, ry) = match size {
                    RadialSize::Exact(a, b) => (a.of(w), if circle { a.of(w) } else { b.of(h) }),
                    RadialSize::ClosestSide if circle => {
                        (low(dx).min(low(dy)), low(dx).min(low(dy)))
                    }
                    RadialSize::ClosestSide => (low(dx), low(dy)),
                    RadialSize::FarthestSide if circle => {
                        (high(dx).max(high(dy)), high(dx).max(high(dy)))
                    }
                    RadialSize::FarthestSide => (high(dx), high(dy)),
                    RadialSize::ClosestCorner => corner(low(dx), low(dy)),
                    RadialSize::FarthestCorner => corner(high(dx), high(dy)),
                };
                let (rx, ry) = (rx.max(0.001), ry.max(0.001));
                (Along::Ellipse(cx, cy, rx, ry), rx)
            }
            Shape::Conic(from, at) => {
                let (cx, cy) = centre(at);
                (Along::Turn(from, cx, cy), 1.0)
            }
        };
        Some(Tile {
            x,
            y,
            w,
            h,
            repeat: l.repeat,
            ramp: Ramp::new(g, length),
            line,
        })
    }

    fn contains(&self, x: f32, y: f32) -> bool {
        (self.repeat[0] || (x >= self.x && x < self.x + self.w))
            && (self.repeat[1] || (y >= self.y && y < self.y + self.h))
    }

    fn color(&self, x: f32, y: f32) -> [f32; 4] {
        let (mut x, mut y) = (x - self.x, y - self.y);
        if self.repeat[0] {
            x = x.rem_euclid(self.w);
        }
        if self.repeat[1] {
            y = y.rem_euclid(self.h);
        }
        let t = match self.line {
            Along::Line(dx, dy, cx, cy, half) => (x - cx) * dx + (y - cy) * dy + half,
            Along::Ellipse(cx, cy, rx, ry) => {
                (((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2)).sqrt() * rx
            }
            Along::Turn(from, cx, cy) => {
                ((f32::atan2(y - cy, x - cx) + PI / 2.0 - from) / TAU).rem_euclid(1.0)
            }
        };
        self.ramp.color(t)
    }
}

/// The line of a linear gradient and its length.
fn line_at(angle: f32, w: f32, h: f32) -> (Along, f32) {
    let (dx, dy) = (angle.sin(), -angle.cos());
    let length = (w * dx).abs() + (h * dy).abs();
    (Along::Line(dx, dy, w / 2.0, h / 2.0, length / 2.0), length)
}

/// Colours along a line.
struct Ramp {
    stops: Vec<(f32, [f32; 4])>,
    repeating: bool,
}

impl Ramp {
    fn new(g: &Gradient, length: f32) -> Ramp {
        let n = g.stops.len();
        let mut at: Vec<Option<f32>> = g
            .stops
            .iter()
            .map(|(_, p)| p.map(|p| p.of(length)))
            .collect();
        at[0] = at[0].or(Some(0.0));
        at[n - 1] = at[n - 1].or(Some(length));
        // A position never goes back.
        let mut last = f32::NEG_INFINITY;
        for p in at.iter_mut().flatten() {
            *p = p.max(last);
            last = *p;
        }
        // Missing positions are spread evenly.
        let mut stops = Vec::with_capacity(n);
        let mut i = 0;
        while i < n {
            if let Some(p) = at[i] {
                stops.push((p, premultiplied(g.stops[i].0)));
                i += 1;
                continue;
            }
            let end = (i..n).find(|k| at[*k].is_some()).unwrap_or(n - 1);
            let (from, to) = (stops[i - 1].0, at[end].unwrap_or(length));
            let gaps = (end - i + 1) as f32;
            for (k, stop) in g.stops[i..end].iter().enumerate() {
                let share = (k + 1) as f32 / gaps;
                stops.push((from + (to - from) * share, premultiplied(stop.0)));
            }
            i = end;
        }
        Ramp {
            stops,
            repeating: g.repeating,
        }
    }

    fn color(&self, mut t: f32) -> [f32; 4] {
        let (first, last) = (self.stops[0], self.stops[self.stops.len() - 1]);
        let span = last.0 - first.0;
        if self.repeating && span > 0.01 {
            t = first.0 + (t - first.0).rem_euclid(span);
        }
        if t < first.0 {
            return first.1;
        }
        let next = self.stops.partition_point(|s| s.0 <= t);
        if next >= self.stops.len() {
            return last.1;
        }
        let (a, b) = (self.stops[next - 1], self.stops[next]);
        let share = (t - a.0) / (b.0 - a.0);
        std::array::from_fn(|k| a.1[k] + (b.1[k] - a.1[k]) * share)
    }
}
