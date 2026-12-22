//! Where things are on the board, in board units (one unit = one pixel at zoom 100 %).
//!
//! The editor draws from these functions and also asks them what is under the pointer, so
//! what the student sees and what they can grab always agree.

use crate::circuit::{Circuit, Component, Pin, Wire};
use crate::part::PartKind;

/// Parts snap to multiples of this.
pub const GRID: i32 = 10;
/// Width of the board at zoom 100 %.
pub const BOARD_W: i32 = 960;
/// Height of the board at zoom 100 %.
pub const BOARD_H: i32 = 560;
/// How close to a pin the pointer must be to grab it (generous, for touch screens).
pub const PIN_REACH: f64 = 13.0;
/// How close to a wire the pointer must be to select it.
pub const WIRE_REACH: f64 = 7.0;

/// A point of the board.
pub type Point = (f64, f64);

/// Width and height of a part.
pub fn size(kind: PartKind) -> (i32, i32) {
    let rows = kind.inputs().max(kind.outputs()).max(2) as i32;
    let width = match kind {
        PartKind::Switch | PartKind::Lamp => 40,
        PartKind::HalfAdder | PartKind::FullAdder | PartKind::Latch | PartKind::FlipFlop => 70,
        _ => 60,
    };
    (width, rows * 20)
}

/// Height of the pin `index` among `count`, from the top of the part.
fn pin_y(kind: PartKind, index: u8, count: usize) -> i32 {
    let (_, h) = size(kind);
    (h - 20 * count as i32) / 2 + 10 + 20 * i32::from(index)
}

/// Where an input pin is.
pub fn input_at(p: &Component, index: u8) -> Point {
    let y = p.y + pin_y(p.kind, index, p.kind.inputs());
    (f64::from(p.x), f64::from(y))
}

/// Where an output pin is.
pub fn output_at(p: &Component, index: u8) -> Point {
    let y = p.y + pin_y(p.kind, index, p.kind.outputs());
    (f64::from(p.x + size(p.kind).0), f64::from(y))
}

/// Rounds a position to the grid.
pub fn snap(v: f64) -> i32 {
    (v / f64::from(GRID)).round() as i32 * GRID
}

/// The four control points of the curve of a wire between two points.
pub fn curve(a: Point, b: Point) -> [Point; 4] {
    if b.0 < a.0 {
        // A wire going back to the left (a loop) arches over or under the parts instead of
        // hiding behind them.
        let arch = if b.1 <= a.1 { -90.0 } else { 90.0 };
        return [a, (a.0 + 80.0, a.1 + arch), (b.0 - 80.0, b.1 + arch), b];
    }
    let reach = ((b.0 - a.0) / 2.0).clamp(30.0, 160.0);
    [a, (a.0 + reach, a.1), (b.0 - reach, b.1), b]
}

/// The curve as an SVG path.
pub fn curve_path(a: Point, b: Point) -> String {
    let [a, c, d, b] = curve(a, b);
    format!(
        "M{},{} C{},{} {},{} {},{}",
        a.0, a.1, c.0, c.1, d.0, d.1, b.0, b.1
    )
}

/// The two ends of a wire, if its parts exist.
pub fn ends(c: &Circuit, w: &Wire) -> Option<(Point, Point)> {
    let from = output_at(c.part(w.from.part)?, w.from.pin);
    let to = input_at(c.part(w.to.part)?, w.to.pin);
    Some((from, to))
}

/// Something on the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    /// An output pin.
    Output(Pin),
    /// An input pin.
    Input(Pin),
    /// The body of a part.
    Part(u32),
    /// The wire into this input.
    Wire(Pin),
}

fn distance(a: Point, b: Point) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The pin nearest to a point, within reach.
pub fn pin_near(c: &Circuit, at: Point) -> Option<Hit> {
    let mut best: Option<(f64, Hit)> = None;
    let mut offer = |d: f64, hit: Hit| {
        if d <= PIN_REACH && best.is_none_or(|(b, _)| d < b) {
            best = Some((d, hit));
        }
    };
    for p in &c.parts {
        for pin in 0..p.kind.outputs() as u8 {
            offer(
                distance(at, output_at(p, pin)),
                Hit::Output(Pin { part: p.id, pin }),
            );
        }
        for pin in 0..p.kind.inputs() as u8 {
            offer(
                distance(at, input_at(p, pin)),
                Hit::Input(Pin { part: p.id, pin }),
            );
        }
    }
    best.map(|(_, h)| h)
}

/// What is under a point: a pin first, then a part, then a wire.
pub fn hit(c: &Circuit, at: Point) -> Option<Hit> {
    if let Some(pin) = pin_near(c, at) {
        return Some(pin);
    }
    // The last part is drawn on top.
    let part = c.parts.iter().rev().find(|p| {
        let (w, h) = size(p.kind);
        let (dx, dy) = (at.0 - f64::from(p.x), at.1 - f64::from(p.y));
        (0.0..=f64::from(w)).contains(&dx) && (0.0..=f64::from(h)).contains(&dy)
    });
    if let Some(p) = part {
        return Some(Hit::Part(p.id));
    }
    c.wires
        .iter()
        .filter_map(|w| {
            let (a, b) = ends(c, w)?;
            Some((wire_distance(at, a, b), w.to))
        })
        .filter(|(d, _)| *d <= WIRE_REACH)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, to)| Hit::Wire(to))
}

/// Distance from a point to the wire between `a` and `b`, measured on short segments.
fn wire_distance(at: Point, a: Point, b: Point) -> f64 {
    const STEPS: u32 = 32;
    let p = curve(a, b);
    let on = |i: u32| {
        let t = f64::from(i) / f64::from(STEPS);
        let u = 1.0 - t;
        let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        let sum = |f: fn(&Point) -> f64| p.iter().zip(k).map(|(p, k)| f(p) * k).sum::<f64>();
        (sum(|p| p.0), sum(|p| p.1))
    };
    (0..STEPS)
        .map(|i| segment_distance(at, on(i), on(i + 1)))
        .fold(f64::INFINITY, f64::min)
}

fn segment_distance(at: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 {
        0.0
    } else {
        (((at.0 - a.0) * dx + (at.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
    };
    distance(at, (a.0 + t * dx, a.1 + t * dy))
}

/// A free place for a new part, as near as possible to `near` (its top-left corner).
pub fn free_place(c: &Circuit, kind: PartKind, near: Point) -> (i32, i32) {
    let (w, h) = size(kind);
    let start = (snap(near.0), snap(near.1));
    let free = |x: i32, y: i32| {
        c.parts.iter().all(|p| {
            let (pw, ph) = size(p.kind);
            // A margin, so that pins of neighbours stay apart.
            x + w + 20 <= p.x || p.x + pw + 20 <= x || y + h + 10 <= p.y || p.y + ph + 10 <= y
        })
    };
    // Rings of growing size around the start.
    (0i32..40)
        .flat_map(|r| (-r..=r).flat_map(move |i| (-r..=r).map(move |j| (i, j, r))))
        .filter(|(i, j, r)| i.abs().max(j.abs()) == *r)
        .map(|(i, j, _)| (start.0 + j * 20, start.1 + i * 20))
        .find(|(x, y)| free(*x, *y))
        .unwrap_or(start)
}

/// The smallest rectangle around all parts: left, top, width, height.
pub fn bounds(c: &Circuit) -> Option<(i32, i32, i32, i32)> {
    let left = c.parts.iter().map(|p| p.x).min()?;
    let top = c.parts.iter().map(|p| p.y).min()?;
    let right = c.parts.iter().map(|p| p.x + size(p.kind).0).max()?;
    let bottom = c.parts.iter().map(|p| p.y + size(p.kind).1).max()?;
    Some((left, top, right - left, bottom - top))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_pins_parts_and_wires() {
        let mut c = Circuit::default();
        let a = c.add(PartKind::Switch, 0, 0);
        let n = c.add(PartKind::Nand, 200, 0);
        let (from, to) = (Pin { part: a, pin: 0 }, Pin { part: n, pin: 1 });
        c.connect(from, to);
        assert_eq!(hit(&c, (42.0, 21.0)), Some(Hit::Output(from)));
        assert_eq!(hit(&c, (195.0, 33.0)), Some(Hit::Input(to)));
        assert_eq!(hit(&c, (230.0, 20.0)), Some(Hit::Part(n)));
        // The middle of the wire is half-way between its ends.
        assert_eq!(hit(&c, (120.0, 26.0)), Some(Hit::Wire(to)));
        assert_eq!(hit(&c, (120.0, 60.0)), None);
    }

    #[test]
    fn new_parts_do_not_land_on_others() {
        let mut c = Circuit::default();
        for _ in 0..60 {
            let (x, y) = free_place(&c, PartKind::Nand, (400.0, 250.0));
            assert!(
                !c.parts
                    .iter()
                    .any(|p| (p.x - x).abs() < 60 && (p.y - y).abs() < 40)
            );
            c.add(PartKind::Nand, x, y);
        }
    }

    #[test]
    fn pins_are_on_the_grid() {
        for kind in PartKind::UNLOCKABLE {
            let p = Component {
                id: 1,
                kind,
                x: 0,
                y: 0,
            };
            for i in 0..kind.inputs() as u8 {
                assert_eq!(input_at(&p, i).1 % f64::from(GRID), 0.0);
            }
        }
    }
}
