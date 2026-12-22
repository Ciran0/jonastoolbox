//! The simulator.
//!
//! Every part takes one *round* to react: in a round, all parts compute their outputs from
//! the signals of the previous round. Rounds repeat until nothing changes. This lets loops
//! work, so students can build memory from gates, and gives each part a delay like a real
//! one.
//!
//! In a perfectly symmetrical loop (two cross-connected gates at power-up) both sides can
//! flip together forever, which real parts never do because one is always a little faster.
//! When the rounds do not settle, the parts are therefore updated one after the other. If
//! that does not settle either, the circuit really oscillates.

use crate::circuit::{Circuit, Pin};
use crate::part::{Memory, PartKind};
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Node {
    id: u32,
    kind: PartKind,
    /// For each input, the node and output pin that feed it.
    inputs: [Option<(usize, usize)>; 3],
    out: [bool; 2],
    memory: Memory,
}

/// A running circuit.
#[derive(Debug, Clone, Default)]
pub struct Sim {
    nodes: Vec<Node>,
    index: HashMap<u32, usize>,
    stable: bool,
}

impl Sim {
    /// Powers a circuit up with every switch off. Wires to missing pins are ignored.
    pub fn new(circuit: &Circuit) -> Self {
        let mut sim = Self::build(circuit);
        sim.settle(true);
        sim
    }

    /// Applies an edited design to a running circuit: switches and signals of the parts
    /// still there are kept, so editing does not erase what a memory holds.
    pub fn update(&mut self, circuit: &Circuit) {
        let mut next = Self::build(circuit);
        for n in &mut next.nodes {
            if let Some(old) = self.index.get(&n.id).map(|i| &self.nodes[*i])
                && old.kind == n.kind
            {
                n.out = old.out;
                n.memory = old.memory;
            }
        }
        // Plugging a wire in is not a clock tick.
        next.settle(true);
        *self = next;
    }

    fn build(circuit: &Circuit) -> Self {
        let index: HashMap<u32, usize> = circuit
            .parts
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id, i))
            .collect();
        let mut nodes: Vec<Node> = circuit
            .parts
            .iter()
            .map(|p| Node {
                id: p.id,
                kind: p.kind,
                inputs: [None; 3],
                out: [false; 2],
                memory: Memory::default(),
            })
            .collect();
        for w in &circuit.wires {
            let (Some(&from), Some(&to)) = (index.get(&w.from.part), index.get(&w.to.part)) else {
                continue;
            };
            let (out, input) = (usize::from(w.from.pin), usize::from(w.to.pin));
            if out < 2 && input < 3 {
                nodes[to].inputs[input] = Some((from, out));
            }
        }
        Self {
            nodes,
            index,
            stable: true,
        }
    }

    /// Sets switches (by part id), then lets the signals settle. Returns whether they did.
    pub fn set(&mut self, switches: &[(u32, bool)]) -> bool {
        for (id, on) in switches {
            if let Some(&i) = self.index.get(id)
                && self.nodes[i].kind == PartKind::Switch
            {
                self.nodes[i].out[0] = *on;
            }
        }
        self.settle(false)
    }

    /// Whether the signals settled after the last change (false: the circuit oscillates).
    pub fn stable(&self) -> bool {
        self.stable
    }

    /// The signal on an output pin.
    pub fn output(&self, pin: Pin) -> bool {
        self.index
            .get(&pin.part)
            .and_then(|i| self.nodes[*i].out.get(usize::from(pin.pin)))
            .copied()
            .unwrap_or(false)
    }

    /// The signal arriving at an input pin (off without a wire).
    pub fn input(&self, pin: Pin) -> bool {
        self.index.get(&pin.part).is_some_and(|i| {
            self.nodes[*i]
                .inputs
                .get(usize::from(pin.pin))
                .copied()
                .flatten()
                .is_some_and(|(n, o)| self.nodes[n].out[o])
        })
    }

    fn inputs(&self, i: usize) -> [bool; 3] {
        self.nodes[i]
            .inputs
            .map(|src| src.is_some_and(|(n, o)| self.nodes[n].out[o]))
    }

    fn settle(&mut self, power_on: bool) -> bool {
        // A signal crosses each part at most once in a circuit without loops; loops of
        // latches need a few passes more.
        let rounds = 2 * self.nodes.len() + 16;
        self.stable = (0..rounds).any(|_| !self.round(power_on))
            || (0..rounds).any(|_| !self.one_by_one(power_on));
        self.stable
    }

    /// All parts at once. Returns whether anything changed.
    fn round(&mut self, power_on: bool) -> bool {
        let inputs: Vec<[bool; 3]> = (0..self.nodes.len()).map(|i| self.inputs(i)).collect();
        let mut changed = false;
        for (n, i) in self.nodes.iter_mut().zip(&inputs) {
            changed |= n.step(i, power_on);
        }
        changed
    }

    /// One part after the other. Returns whether anything changed.
    fn one_by_one(&mut self, power_on: bool) -> bool {
        let mut changed = false;
        for i in 0..self.nodes.len() {
            let inputs = self.inputs(i);
            changed |= self.nodes[i].step(&inputs, power_on);
        }
        changed
    }
}

impl Node {
    fn step(&mut self, inputs: &[bool; 3], power_on: bool) -> bool {
        if self.kind == PartKind::Switch {
            return false;
        }
        let out = self.kind.eval(inputs, &mut self.memory, power_on);
        let changed = out != self.out;
        self.out = out;
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn pin(part: u32) -> Pin {
        Pin { part, pin: 0 }
    }

    #[test]
    fn a_gate_looped_on_itself_oscillates() {
        let mut c = Circuit::default();
        let n = c.add(PartKind::Not, 0, 0);
        assert!(c.connect(pin(n), pin(n)));
        assert!(!Sim::new(&c).stable());
    }

    #[test]
    fn cross_connected_nands_remember() {
        let mut c = Circuit::default();
        let s = c.add(PartKind::Switch, 0, 0);
        let r = c.add(PartKind::Switch, 0, 0);
        let p = c.add(PartKind::Nand, 0, 0);
        let q = c.add(PartKind::Nand, 0, 0);
        let at = |part, pin| Pin { part, pin };
        c.connect(at(s, 0), at(p, 0));
        c.connect(at(q, 0), at(p, 1));
        c.connect(at(r, 0), at(q, 0));
        c.connect(at(p, 0), at(q, 1));
        let mut sim = Sim::new(&c);
        assert!(sim.set(&[(s, false), (r, true)]));
        assert!(sim.output(pin(p)));
        assert!(sim.set(&[(s, true)]));
        assert!(sim.output(pin(p)), "kept");
        assert!(sim.set(&[(r, false)]));
        assert!(sim.set(&[(r, true)]));
        assert!(!sim.output(pin(p)), "kept off");
        // Both released together: the tie is broken instead of oscillating.
        assert!(sim.set(&[(s, false), (r, false)]));
        assert!(sim.set(&[(s, true), (r, true)]));
        assert_ne!(sim.output(pin(p)), sim.output(pin(q)));
    }

    #[test]
    fn editing_keeps_switches_and_memory() {
        let mut c = Circuit::default();
        let d = c.add(PartKind::Switch, 0, 0);
        let k = c.add(PartKind::Switch, 0, 0);
        let f = c.add(PartKind::FlipFlop, 0, 0);
        c.connect(pin(d), pin(f));
        c.connect(pin(k), Pin { part: f, pin: 1 });
        let mut sim = Sim::new(&c);
        sim.set(&[(d, true)]);
        sim.set(&[(k, true)]);
        assert!(sim.output(pin(f)));
        sim.set(&[(d, false)]);
        let l = c.add(PartKind::Lamp, 0, 0);
        c.connect(pin(f), pin(l));
        sim.update(&c);
        assert!(sim.input(pin(l)) && sim.output(pin(k)) && !sim.output(pin(d)));
    }

    proptest! {
        /// Any valid design runs without panicking, and a settled circuit is consistent:
        /// every memoryless part shows what its inputs say.
        #[test]
        fn random_circuits_settle_consistently(
            kinds in prop::collection::vec(0usize..14, 1..25),
            links in prop::collection::vec((0usize..25, 0u8..2, 0usize..25, 0u8..3), 0..60),
            presses in prop::collection::vec((0usize..25, any::<bool>()), 0..10),
        ) {
            let mut c = Circuit::default();
            for k in &kinds {
                let kind = match k {
                    0 => PartKind::Switch,
                    1 => PartKind::Lamp,
                    n => PartKind::UNLOCKABLE[n - 2],
                };
                c.add(kind, 0, 0);
            }
            let id = |i: usize| (i % kinds.len()) as u32 + 1;
            for (f, fp, t, tp) in links {
                c.connect(Pin { part: id(f), pin: fp }, Pin { part: id(t), pin: tp });
            }
            prop_assert_eq!(c.validate(), Ok(()));
            let mut sim = Sim::new(&c);
            for (s, on) in presses {
                if !sim.set(&[(id(s), on)]) {
                    continue;
                }
                for p in &c.parts {
                    if matches!(p.kind, PartKind::Switch | PartKind::Lamp | PartKind::Latch | PartKind::FlipFlop) {
                        continue;
                    }
                    let i = [0, 1, 2].map(|pin| sim.input(Pin { part: p.id, pin }));
                    let want = p.kind.eval(&i, &mut Memory::default(), false);
                    prop_assert_eq!(sim.output(pin(p.id)), want[0]);
                }
            }
        }
    }
}
