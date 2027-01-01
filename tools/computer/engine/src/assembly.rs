//! Building a PC: each component goes to its place, in a possible order.

use crate::{Tr, parts};

/// A component to install.
#[derive(Debug)]
pub struct Component {
    /// The id of the part (scene "inside").
    pub id: &'static str,
    /// The place it goes to (see [`SLOTS`]).
    pub slot: &'static str,
    /// What must be installed before, in the order in which it is asked for.
    pub after: &'static [&'static str],
}

/// The places. The cooler goes on the processor, so both use `cpu`.
pub const SLOTS: [&str; 8] = [
    "motherboard",
    "cpu",
    "ram",
    "ssd",
    "gpu",
    "psu",
    "hdd",
    "power-connector",
];

const fn c(id: &'static str, slot: &'static str, after: &'static [&'static str]) -> Component {
    Component { id, slot, after }
}

/// The components.
pub static COMPONENTS: [Component; 9] = [
    c("motherboard", "motherboard", &[]),
    c("cpu", "cpu", &["motherboard"]),
    c("cooler", "cpu", &["motherboard", "cpu"]),
    c("ram", "ram", &["motherboard"]),
    c("ssd", "ssd", &["motherboard"]),
    c("gpu", "gpu", &["motherboard"]),
    c("psu", "psu", &[]),
    c("hdd", "hdd", &[]),
    c(
        "power-connector",
        "power-connector",
        &["motherboard", "psu"],
    ),
];

/// Most moves accepted.
pub const MAX_MOVES: usize = 200;

/// What happened when a component was put somewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// It is installed.
    Installed,
    /// It does not go there.
    WrongSlot,
    /// Another component must be installed first.
    Needs(&'static str),
    /// Unknown or already installed: nothing happens, and it is not a mistake.
    Ignored,
}

/// A PC being built.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Assembly {
    installed: Vec<&'static str>,
    missed: Vec<&'static str>,
    mistakes: u32,
}

impl Assembly {
    /// Puts a component in a place.
    pub fn place(&mut self, component: &str, slot: &str) -> Outcome {
        let Some(c) = COMPONENTS.iter().find(|c| c.id == component) else {
            return Outcome::Ignored;
        };
        if self.has(c.id) {
            return Outcome::Ignored;
        }
        let missing = c.after.iter().copied().find(|a| !self.has(a));
        let outcome = match missing {
            Some(m) => Outcome::Needs(m),
            None if c.slot != slot => Outcome::WrongSlot,
            None => {
                self.installed.push(c.id);
                return Outcome::Installed;
            }
        };
        self.mistakes += 1;
        if !self.missed.contains(&c.id) {
            self.missed.push(c.id);
        }
        outcome
    }

    /// Whether a component is installed.
    pub fn has(&self, id: &str) -> bool {
        self.installed.contains(&id)
    }

    /// Whether the PC is complete.
    pub fn complete(&self) -> bool {
        self.installed.len() == COMPONENTS.len()
    }

    /// Wrong moves.
    pub fn mistakes(&self) -> u32 {
        self.mistakes
    }

    /// Components put wrongly at least once.
    pub fn missed(&self) -> &[&'static str] {
        &self.missed
    }
}

/// The name of a component.
pub fn component_name(id: &str) -> Option<Tr> {
    parts::part(id).map(|p| p.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pc_can_be_built_in_the_listed_order() {
        let mut a = Assembly::default();
        for c in &COMPONENTS {
            assert!(SLOTS.contains(&c.slot));
            assert!(component_name(c.id).is_some());
            assert_eq!(a.place(c.id, c.slot), Outcome::Installed);
        }
        assert!(a.complete());
        assert_eq!(a.mistakes(), 0);
    }

    #[test]
    fn order_and_places_matter() {
        let mut a = Assembly::default();
        assert_eq!(a.place("cooler", "cpu"), Outcome::Needs("motherboard"));
        a.place("motherboard", "motherboard");
        assert_eq!(a.place("cooler", "cpu"), Outcome::Needs("cpu"));
        assert_eq!(a.place("ram", "gpu"), Outcome::WrongSlot);
        assert_eq!(a.place("motherboard", "gpu"), Outcome::Ignored);
        assert_eq!(a.mistakes(), 3);
        assert_eq!(a.missed(), ["cooler", "ram"]);
        assert!(!a.complete());
    }
}
