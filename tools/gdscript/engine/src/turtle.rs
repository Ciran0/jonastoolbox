//! The turtle: a host that draws lines, for visual exercises.
//!
//! The turtle starts at (0, 0) facing right. As in Godot's 2D space, *y* grows downward,
//! so `turn_right(90)` makes it face down. Functions:
//!
//! - `move_forward(distance)`: moves and draws a line;
//! - `turn_right(degrees)` / `turn_left(degrees)`: rotates;
//! - `jump(x, y)`: moves by (x, y) without drawing.

use crate::analyze::HostFn;
use crate::error::ErrorKind;
use crate::interp::Host;
use crate::value::Val;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// What the turtle drew.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Drawing {
    /// Lines, as (x1, y1, x2, y2).
    pub segments: Vec<(f64, f64, f64, f64)>,
    /// Final position.
    pub x: f64,
    /// Final position.
    pub y: f64,
    /// Final heading in degrees (0 = right, 90 = down).
    pub angle: f64,
}

/// Most lines a drawing may have (more is surely an endless loop).
pub const MAX_SEGMENTS: usize = 5_000;

/// The turtle host.
#[derive(Debug, Default)]
pub struct Turtle {
    /// The drawing so far.
    pub drawing: Drawing,
}

const FUNCTIONS: &[HostFn] = &[
    ("move_forward", 1, 1),
    ("turn_right", 1, 1),
    ("turn_left", 1, 1),
    ("jump", 2, 2),
];

impl Host for Turtle {
    fn functions(&self) -> &'static [HostFn] {
        FUNCTIONS
    }

    fn call(&mut self, name: &str, args: &[Val]) -> Result<Val, ErrorKind> {
        let num = |i: usize| -> Result<f64, ErrorKind> {
            args.get(i)
                .and_then(Val::as_f64)
                .ok_or_else(|| ErrorKind::BadArgument {
                    name: name.to_string(),
                    found: args.get(i).map_or("null", Val::type_name).to_string(),
                })
        };
        let d = &mut self.drawing;
        match name {
            "move_forward" => {
                let dist = num(0)?;
                let rad = d.angle.to_radians();
                let (nx, ny) = (d.x + dist * rad.cos(), d.y + dist * rad.sin());
                if d.segments.len() >= MAX_SEGMENTS {
                    return Err(ErrorKind::TooManySteps);
                }
                d.segments.push((d.x, d.y, nx, ny));
                d.x = nx;
                d.y = ny;
            }
            "turn_right" => d.angle = (d.angle + num(0)?).rem_euclid(360.0),
            "turn_left" => d.angle = (d.angle - num(0)?).rem_euclid(360.0),
            "jump" => {
                d.x += num(0)?;
                d.y += num(1)?;
            }
            _ => {
                return Err(ErrorKind::UnknownFunction {
                    name: name.to_string(),
                    suggestion: None,
                });
            }
        }
        Ok(Val::Null)
    }
}

impl Drawing {
    /// The points the lines pass through, sampled every unit and rounded: two drawings with
    /// the same lines have the same points, whatever the order or direction they were
    /// drawn in, and however a line was split (`move_forward(50)` twice = once 100).
    pub fn pixels(&self) -> HashSet<(i64, i64)> {
        let mut out = HashSet::new();
        for (x1, y1, x2, y2) in &self.segments {
            let len = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
            let n = len.ceil().max(1.0) as usize;
            for i in 0..=n {
                let t = i as f64 / n as f64;
                out.insert((
                    (x1 + (x2 - x1) * t).round() as i64,
                    (y1 + (y2 - y1) * t).round() as i64,
                ));
            }
        }
        out
    }

    /// Whether two drawings look the same (at most 3 % of the points differ).
    pub fn same_as(&self, other: &Drawing) -> bool {
        let (a, b) = (self.pixels(), other.pixels());
        if a.is_empty() || b.is_empty() {
            return a.is_empty() && b.is_empty();
        }
        let diff = a.symmetric_difference(&b).count();
        diff as f64 <= 0.03 * a.len().max(b.len()) as f64
    }

    /// Bounding box (min x, min y, max x, max y), including the turtle; for display.
    pub fn bounds(&self) -> (f64, f64, f64, f64) {
        let mut b = (
            self.x.min(0.0),
            self.y.min(0.0),
            self.x.max(0.0),
            self.y.max(0.0),
        );
        for (x1, y1, x2, y2) in &self.segments {
            b.0 = b.0.min(*x1).min(*x2);
            b.1 = b.1.min(*y1).min(*y2);
            b.2 = b.2.max(*x1).max(*x2);
            b.3 = b.3.max(*y1).max(*y2);
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(cmds: &[(&str, &[f64])]) -> Drawing {
        let mut t = Turtle::default();
        for (name, args) in cmds {
            let args: Vec<Val> = args.iter().map(|a| Val::Float(*a)).collect();
            t.call(name, &args).expect("valid call");
        }
        t.drawing
    }

    #[test]
    fn a_square_closes() {
        let mut cmds = Vec::new();
        for _ in 0..4 {
            cmds.push(("move_forward", &[100.0][..]));
            cmds.push(("turn_right", &[90.0][..]));
        }
        let d = draw(&cmds);
        assert_eq!(d.segments.len(), 4);
        assert!(d.x.abs() < 1e-9 && d.y.abs() < 1e-9);
        assert!(
            (d.segments[1].3 - 100.0).abs() < 1e-9,
            "second side goes down"
        );
    }

    #[test]
    fn same_drawing_whatever_the_order_or_split() {
        let a = draw(&[
            ("move_forward", &[100.0]),
            ("turn_right", &[90.0]),
            ("move_forward", &[50.0]),
        ]);
        let b = draw(&[
            ("turn_right", &[90.0]),
            ("jump", &[100.0, 0.0]),
            ("move_forward", &[25.0]),
            ("move_forward", &[25.0]),
            ("jump", &[-100.0, -50.0]),
            ("turn_left", &[90.0]),
            ("move_forward", &[100.0]),
        ]);
        assert!(a.same_as(&b));
        let c = draw(&[("move_forward", &[100.0])]);
        assert!(!a.same_as(&c));
    }
}
