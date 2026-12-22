//! The kinds of parts and what each one computes.

use serde::{Deserialize, Serialize};

/// A kind of part. The names are stored in saved designs: never rename a variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartKind {
    /// An input of the circuit, which the student switches on and off.
    Switch,
    /// An output of the circuit.
    Lamp,
    /// Off only when both inputs are on: the part everything else is made of.
    Nand,
    /// The opposite of its input.
    Not,
    /// On when both inputs are on.
    And,
    /// On when at least one input is on.
    Or,
    /// The opposite of [`PartKind::Or`].
    Nor,
    /// On when the inputs differ.
    Xor,
    /// On when the inputs are equal.
    Xnor,
    /// Selector: inputs S, A, B; gives A when S is off, B when S is on.
    Mux,
    /// Adds two bits: outputs sum, carry.
    HalfAdder,
    /// Adds three bits: outputs sum, carry.
    FullAdder,
    /// D latch: inputs D, E; follows D while E is on, remembers while E is off.
    Latch,
    /// D flip-flop: inputs D, C; copies D at the moment C turns on.
    FlipFlop,
}

/// What a part with memory remembers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Memory {
    /// The bit kept.
    pub q: bool,
    /// The clock at the previous evaluation, to notice when it turns on.
    pub clock: bool,
}

impl PartKind {
    /// Every kind that can be unlocked, in the order of the course.
    pub const UNLOCKABLE: [Self; 12] = [
        Self::Nand,
        Self::Not,
        Self::And,
        Self::Or,
        Self::Nor,
        Self::Xor,
        Self::Xnor,
        Self::Mux,
        Self::HalfAdder,
        Self::FullAdder,
        Self::Latch,
        Self::FlipFlop,
    ];

    /// Number of input pins.
    pub fn inputs(self) -> usize {
        match self {
            Self::Switch => 0,
            Self::Lamp | Self::Not => 1,
            Self::Mux | Self::FullAdder => 3,
            _ => 2,
        }
    }

    /// Number of output pins.
    pub fn outputs(self) -> usize {
        match self {
            Self::Lamp => 0,
            Self::HalfAdder | Self::FullAdder => 2,
            _ => 1,
        }
    }

    /// Names of the input pins, shown on parts whose inputs are not interchangeable.
    pub fn input_names(self) -> &'static [&'static str] {
        match self {
            Self::Mux => &["S", "A", "B"],
            Self::Latch => &["D", "E"],
            Self::FlipFlop => &["D", "C"],
            _ => &[],
        }
    }

    /// Names of the output pins, shown on parts with several outputs (Σ sum, C carry).
    pub fn output_names(self) -> &'static [&'static str] {
        match self {
            Self::HalfAdder | Self::FullAdder => &["Σ", "C"],
            Self::Latch | Self::FlipFlop => &["Q"],
            _ => &[],
        }
    }

    /// How many NAND gates the part is worth, to compare the size of designs.
    pub fn nands(self) -> u32 {
        match self {
            Self::Switch | Self::Lamp => 0,
            Self::Nand | Self::Not => 1,
            Self::And => 2,
            Self::Or => 3,
            Self::Nor | Self::Xor | Self::Mux | Self::Latch => 4,
            Self::Xnor | Self::HalfAdder => 5,
            Self::FullAdder | Self::FlipFlop => 9,
        }
    }

    /// Computes the outputs (at most two; unused ones are off) from the inputs. `memory`
    /// is updated by the parts that have one. While `power_on` is true, a flip-flop only
    /// observes its clock: signals settling at power-up are not clock ticks.
    pub fn eval(self, i: &[bool; 3], memory: &mut Memory, power_on: bool) -> [bool; 2] {
        let [a, b, c] = *i;
        let one = |x| [x, false];
        match self {
            Self::Switch | Self::Lamp => [false; 2],
            Self::Nand => one(!(a && b)),
            Self::Not => one(!a),
            Self::And => one(a && b),
            Self::Or => one(a || b),
            Self::Nor => one(!(a || b)),
            Self::Xor => one(a != b),
            Self::Xnor => one(a == b),
            Self::Mux => one(if a { c } else { b }),
            Self::HalfAdder => [a != b, a && b],
            Self::FullAdder => {
                let n = u8::from(a) + u8::from(b) + u8::from(c);
                [n % 2 == 1, n >= 2]
            }
            Self::Latch => {
                if b {
                    memory.q = a;
                }
                one(memory.q)
            }
            Self::FlipFlop => {
                if b && !memory.clock && !power_on {
                    memory.q = a;
                }
                memory.clock = b;
                one(memory.q)
            }
        }
    }
}
