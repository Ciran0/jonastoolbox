//! A design: parts placed on the board and wires between their pins.

use crate::PartKind;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Most parts in a design (switches and lamps included).
pub const MAX_PARTS: usize = 200;
/// Largest coordinate, in either direction.
pub const MAX_COORD: i32 = 5_000;

/// A placed part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Component {
    /// Identifies the part in the design.
    pub id: u32,
    /// What it is.
    pub kind: PartKind,
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
}

/// One pin of a part: an output or an input depending on where it is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Pin {
    /// The part's id.
    pub part: u32,
    /// The pin's index among the part's outputs (or inputs).
    pub pin: u8,
}

/// A wire from an output pin to an input pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Wire {
    /// The output it starts from.
    pub from: Pin,
    /// The input it feeds.
    pub to: Pin,
}

/// A design. An input pin takes at most one wire; an output can feed many.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Circuit {
    /// The parts. The order of switches and lamps is their order in truth tables.
    pub parts: Vec<Component>,
    /// The wires.
    pub wires: Vec<Wire>,
}

/// Why a design is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CircuitError {
    /// More than [`MAX_PARTS`] parts.
    TooBig,
    /// Two parts with the same id.
    DuplicateId,
    /// A part outside the board.
    OutOfBoard,
    /// A wire to a part or a pin that does not exist.
    BadWire,
    /// Two wires into the same input.
    TwoWires,
    /// The level's own switches and lamps were changed.
    WrongPins,
    /// A part that the level does not offer.
    ForbiddenPart,
}

impl Circuit {
    /// The part with this id.
    pub fn part(&self, id: u32) -> Option<&Component> {
        self.parts.iter().find(|p| p.id == id)
    }

    /// The parts of a kind, in order.
    pub fn of_kind(&self, kind: PartKind) -> impl Iterator<Item = &Component> {
        self.parts.iter().filter(move |p| p.kind == kind)
    }

    /// Adds a part and returns its id.
    pub fn add(&mut self, kind: PartKind, x: i32, y: i32) -> u32 {
        let id = self.parts.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        self.parts.push(Component { id, kind, x, y });
        id
    }

    /// Moves a part (kept inside the board).
    pub fn move_to(&mut self, id: u32, x: i32, y: i32) {
        if let Some(p) = self.parts.iter_mut().find(|p| p.id == id) {
            p.x = x.clamp(-MAX_COORD, MAX_COORD);
            p.y = y.clamp(-MAX_COORD, MAX_COORD);
        }
    }

    /// Connects an output to an input, replacing the wire already there. Returns whether
    /// the pins exist.
    pub fn connect(&mut self, from: Pin, to: Pin) -> bool {
        let wire = Wire { from, to };
        if !self.wire_fits(&wire) {
            return false;
        }
        self.wires.retain(|w| w.to != to);
        self.wires.push(wire);
        true
    }

    /// Removes the wire into an input.
    pub fn disconnect(&mut self, to: Pin) {
        self.wires.retain(|w| w.to != to);
    }

    /// Removes a part and its wires.
    pub fn remove(&mut self, id: u32) {
        self.parts.retain(|p| p.id != id);
        self.wires.retain(|w| w.from.part != id && w.to.part != id);
    }

    /// The size of the design in NAND gates.
    pub fn nands(&self) -> u32 {
        self.parts.iter().map(|p| p.kind.nands()).sum()
    }

    /// Input pins without a wire (they count as off).
    pub fn unconnected(&self) -> usize {
        let pins: usize = self.parts.iter().map(|p| p.kind.inputs()).sum();
        pins.saturating_sub(self.wires.len())
    }

    fn wire_fits(&self, w: &Wire) -> bool {
        let fits = |pin: Pin, count: fn(PartKind) -> usize| {
            self.part(pin.part)
                .is_some_and(|p| usize::from(pin.pin) < count(p.kind))
        };
        fits(w.from, PartKind::outputs) && fits(w.to, PartKind::inputs)
    }

    /// Checks that the design is well formed. Designs from the browser must pass this
    /// before anything else is done with them.
    pub fn validate(&self) -> Result<(), CircuitError> {
        // An input takes one wire and a part has at most three inputs.
        if self.parts.len() > MAX_PARTS || self.wires.len() > MAX_PARTS * 3 {
            return Err(CircuitError::TooBig);
        }
        let ids: BTreeSet<u32> = self.parts.iter().map(|p| p.id).collect();
        // The largest id is refused too: `add` counts one further.
        if ids.len() != self.parts.len() || ids.contains(&u32::MAX) {
            return Err(CircuitError::DuplicateId);
        }
        let inside = |v: i32| (-MAX_COORD..=MAX_COORD).contains(&v);
        if !self.parts.iter().all(|p| inside(p.x) && inside(p.y)) {
            return Err(CircuitError::OutOfBoard);
        }
        if !self.wires.iter().all(|w| self.wire_fits(w)) {
            return Err(CircuitError::BadWire);
        }
        let targets: BTreeSet<Pin> = self.wires.iter().map(|w| w.to).collect();
        if targets.len() != self.wires.len() {
            return Err(CircuitError::TwoWires);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin(part: u32, pin: u8) -> Pin {
        Pin { part, pin }
    }

    #[test]
    fn edits_keep_the_design_valid() {
        let mut c = Circuit::default();
        let a = c.add(PartKind::Switch, 0, 0);
        let n = c.add(PartKind::Nand, 100, 0);
        let l = c.add(PartKind::Lamp, 200, 0);
        assert!(c.connect(pin(a, 0), pin(n, 0)));
        assert!(c.connect(pin(a, 0), pin(n, 1)));
        assert!(c.connect(pin(n, 0), pin(l, 0)));
        assert!(!c.connect(pin(l, 0), pin(n, 0)), "a lamp has no output");
        assert!(!c.connect(pin(a, 0), pin(n, 2)), "no third input");
        // A second wire into the lamp replaces the first.
        assert!(c.connect(pin(a, 0), pin(l, 0)));
        assert_eq!((c.wires.len(), c.unconnected()), (3, 0));
        assert_eq!(c.validate(), Ok(()));
        c.remove(n);
        assert_eq!(c.wires.len(), 1);
        assert_eq!(c.validate(), Ok(()));
        c.disconnect(pin(l, 0));
        assert_eq!(c.unconnected(), 1);
    }

    #[test]
    fn malformed_designs_are_refused() {
        let mut c = Circuit::default();
        let a = c.add(PartKind::Switch, 0, 0);
        let l = c.add(PartKind::Lamp, 100, 0);
        let wire = Wire {
            from: pin(a, 0),
            to: pin(l, 0),
        };
        let with = |f: &dyn Fn(&mut Circuit)| {
            let mut c = c.clone();
            f(&mut c);
            c.validate()
        };
        assert_eq!(
            with(&|c| c.wires = vec![wire, wire]),
            Err(CircuitError::TwoWires)
        );
        assert_eq!(
            with(&|c| c.wires.push(Wire {
                from: pin(9, 0),
                to: pin(l, 0)
            })),
            Err(CircuitError::BadWire)
        );
        assert_eq!(with(&|c| c.parts[1].id = a), Err(CircuitError::DuplicateId));
        assert_eq!(
            with(&|c| c.parts[0].x = i32::MIN),
            Err(CircuitError::OutOfBoard)
        );
        assert_eq!(
            with(&|c| (0..MAX_PARTS).for_each(|_| {
                c.add(PartKind::Not, 0, 0);
            })),
            Err(CircuitError::TooBig)
        );
    }
}
