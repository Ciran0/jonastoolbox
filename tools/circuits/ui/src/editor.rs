//! The state of a design being edited: the design, its live signals, undo and selection.

use jt_circuits_engine::circuit::MAX_PARTS;
use jt_circuits_engine::{Circuit, PartKind, Pin, Sim};
use leptos::prelude::*;

/// Edits that can be undone.
const MAX_UNDO: usize = 200;

/// What is selected on the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection {
    /// A part.
    Part(u32),
    /// The wire into this input.
    Wire(Pin),
}

/// What the student may change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// A level: its switches and lamps can be moved but not removed.
    Level,
    /// Everything can be changed.
    Sandbox,
    /// Nothing but the switches (the teacher looking at a design).
    ReadOnly,
}

/// A design being edited. Copyable: all its fields are handles to signals.
#[derive(Debug, Clone, Copy)]
pub struct Editor {
    /// The design. Change it only through the methods, which keep `sim` in step.
    pub circuit: RwSignal<Circuit>,
    /// The running circuit.
    pub sim: RwSignal<Sim>,
    /// The selected part or wire.
    pub selection: RwSignal<Option<Selection>>,
    /// What may be changed.
    pub mode: Mode,
    undo: RwSignal<Vec<Circuit>>,
    redo: RwSignal<Vec<Circuit>>,
}

impl Editor {
    /// Starts editing a design.
    pub fn new(circuit: Circuit, mode: Mode) -> Self {
        Self {
            sim: RwSignal::new(Sim::new(&circuit)),
            circuit: RwSignal::new(circuit),
            selection: RwSignal::new(None),
            mode,
            undo: RwSignal::new(Vec::new()),
            redo: RwSignal::new(Vec::new()),
        }
    }

    fn refresh(&self) {
        self.circuit
            .with_untracked(|c| self.sim.update(|s| s.update(c)));
        // The selected thing may be gone.
        let gone = self
            .circuit
            .with_untracked(|c| match self.selection.get_untracked() {
                None => false,
                Some(Selection::Part(id)) => c.part(id).is_none(),
                Some(Selection::Wire(to)) => !c.wires.iter().any(|w| w.to == to),
            });
        if gone {
            self.selection.set(None);
        }
    }

    /// Records that the design was changed from `before`, so that it can be undone.
    /// Does nothing if they are the same.
    pub fn committed(&self, before: Circuit) {
        if self.circuit.with_untracked(|c| *c == before) {
            return;
        }
        self.undo.update(|u| {
            if u.len() == MAX_UNDO {
                u.remove(0);
            }
            u.push(before);
        });
        self.redo.update(Vec::clear);
        self.refresh();
    }

    /// Changes the design.
    pub fn edit(&self, f: impl FnOnce(&mut Circuit)) {
        if self.mode == Mode::ReadOnly {
            return;
        }
        let before = self.circuit.get_untracked();
        self.circuit.update(f);
        self.committed(before);
    }

    /// Moves a part during a drag, without an undo step (see [`Self::committed`]).
    pub fn drag_to(&self, id: u32, x: i32, y: i32) {
        // Skips the redraw when the pointer stays in the same grid square.
        let same = self
            .circuit
            .with_untracked(|c| c.part(id).is_none_or(|p| (p.x, p.y) == (x, y)));
        if !same {
            self.circuit.update(|c| c.move_to(id, x, y));
        }
    }

    /// Adds a part near a point and selects it.
    pub fn add(&self, kind: PartKind, near: (f64, f64)) {
        self.edit(|c| {
            if c.parts.len() < MAX_PARTS {
                let (x, y) = jt_circuits_engine::geometry::free_place(c, kind, near);
                let id = c.add(kind, x, y);
                self.selection.set(Some(Selection::Part(id)));
            }
        });
    }

    /// Whether the selected thing may be removed.
    pub fn can_delete(&self) -> bool {
        match (self.selection.get(), self.mode) {
            (None, _) | (_, Mode::ReadOnly) => false,
            (Some(Selection::Part(id)), Mode::Level) => self.circuit.with(|c| {
                c.part(id)
                    .is_some_and(|p| !matches!(p.kind, PartKind::Switch | PartKind::Lamp))
            }),
            _ => true,
        }
    }

    /// Removes the selected part or wire.
    pub fn delete_selected(&self) {
        if !untrack(|| self.can_delete()) {
            return;
        }
        match self.selection.get_untracked() {
            Some(Selection::Part(id)) => self.edit(|c| c.remove(id)),
            Some(Selection::Wire(to)) => self.edit(|c| c.disconnect(to)),
            None => {}
        }
    }

    /// Turns a switch on or off.
    pub fn toggle(&self, id: u32) {
        self.sim.update(|s| {
            let on = s.output(Pin { part: id, pin: 0 });
            s.set(&[(id, !on)]);
        });
    }

    fn step(&self, from: RwSignal<Vec<Circuit>>, to: RwSignal<Vec<Circuit>>) {
        if let Some(c) = from.try_update(Vec::pop).flatten() {
            to.update(|t| t.push(self.circuit.get_untracked()));
            self.circuit.set(c);
            self.refresh();
        }
    }

    /// Undoes the last edit.
    pub fn undo(&self) {
        self.step(self.undo, self.redo);
    }

    /// Redoes the last undone edit.
    pub fn redo(&self) {
        self.step(self.redo, self.undo);
    }

    /// Whether there is something to undo.
    pub fn can_undo(&self) -> bool {
        self.undo.with(|u| !u.is_empty())
    }

    /// Whether there is something to redo.
    pub fn can_redo(&self) -> bool {
        self.redo.with(|r| !r.is_empty())
    }
}
