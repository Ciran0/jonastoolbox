//! Grading a design against a level.

use crate::circuit::{Circuit, CircuitError};
use crate::levels::{Level, Tests};
use crate::part::PartKind;
use crate::sim::Sim;
use serde::{Deserialize, Serialize};

/// Truth tables up to this many rows are shown in full; from longer ones, only the first
/// failing rows are reported.
pub const FULL_TABLE: usize = 16;
/// Failing rows reported for a long table.
const FAILURES_SHOWN: usize = 8;

/// One row of a truth table, or one step of a sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    /// Position in the level's tests.
    pub index: usize,
    /// The switches.
    pub inputs: Vec<bool>,
    /// The lamps wanted (`None`: anything).
    pub expected: Vec<Option<bool>>,
    /// The lamps obtained; `None`: not run.
    pub got: Option<Vec<bool>>,
    /// Whether the signals settled.
    pub stable: bool,
}

impl Row {
    /// Whether the lamps are as wanted.
    pub fn ok(&self) -> bool {
        self.stable
            && self.got.as_ref().is_some_and(|got| {
                got.iter()
                    .zip(&self.expected)
                    .all(|(g, e)| e.is_none_or(|e| e == *g))
            })
    }
}

/// The result of a check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// Whether every row is right.
    pub solved: bool,
    /// Rows tested.
    pub total: usize,
    /// Rows that are right.
    pub right: usize,
    /// Rows to show (see [`FULL_TABLE`]).
    pub rows: Vec<Row>,
    /// Whether the circuit oscillated (the test then stops).
    pub oscillates: bool,
    /// Size of the design in NAND gates.
    pub nands: u32,
    /// Parts used, without switches and lamps.
    pub parts: usize,
}

/// The rows of a level's tests, not run yet.
pub fn rows(level: &Level) -> Vec<Row> {
    let row = |index, inputs, expected| Row {
        index,
        inputs,
        expected,
        got: None,
        stable: true,
    };
    match level.tests {
        Tests::Table(f) => (0..1usize << level.inputs.len())
            .map(|n| {
                let bits = level.inputs.len();
                let inputs: Vec<bool> = (0..bits).map(|b| n >> (bits - 1 - b) & 1 == 1).collect();
                let expected = f(&inputs).into_iter().map(Some).collect();
                row(n, inputs, expected)
            })
            .collect(),
        Tests::Steps(steps) => steps
            .iter()
            .enumerate()
            .map(|(n, (i, o))| {
                let expected = o.chars().map(|c| (c != '-').then_some(c == '1')).collect();
                row(n, i.chars().map(|c| c == '1').collect(), expected)
            })
            .collect(),
    }
}

/// Checks that a design is well formed and respects the level: its switches and lamps
/// unchanged, and only the parts it offers.
pub fn validate(level: &Level, c: &Circuit) -> Result<(), CircuitError> {
    c.validate()?;
    let ids = |kind| c.of_kind(kind).map(|p| p.id).collect::<Vec<_>>();
    let (n, m) = (level.inputs.len() as u32, level.outputs.len() as u32);
    if ids(PartKind::Switch) != (1..=n).collect::<Vec<_>>()
        || ids(PartKind::Lamp) != (n + 1..=n + m).collect::<Vec<_>>()
    {
        return Err(CircuitError::WrongPins);
    }
    let allowed = level.parts();
    let fits = |k: PartKind| matches!(k, PartKind::Switch | PartKind::Lamp) || allowed.contains(&k);
    if c.parts.iter().all(|p| fits(p.kind)) {
        Ok(())
    } else {
        Err(CircuitError::ForbiddenPart)
    }
}

/// Runs a design through all the tests of a level.
pub fn check_level(level: &Level, c: &Circuit) -> Result<Report, CircuitError> {
    validate(level, c)?;
    let mut rows = rows(level);
    let fresh = Sim::new(c);
    let mut sim = fresh.clone();
    let mut oscillates = false;
    for row in &mut rows {
        // Each row of a truth table starts from a fresh circuit: the result may depend
        // only on the switches. A sequence keeps what the circuit remembers.
        if matches!(level.tests, Tests::Table(_)) {
            sim = fresh.clone();
        }
        row.stable = press(&mut sim, c, &row.inputs);
        row.got = Some(lamps(&sim, c));
        if !row.stable {
            // Every further row would cost the full budget of rounds.
            oscillates = true;
            break;
        }
    }
    let total = rows.len();
    let right = rows.iter().filter(|r| r.ok()).count();
    if total > FULL_TABLE {
        rows.retain(|r| r.got.is_some() && !r.ok());
        rows.truncate(FAILURES_SHOWN);
    }
    Ok(Report {
        solved: right == total,
        total,
        right,
        rows,
        oscillates,
        nands: c.nands(),
        parts: c.parts.len() - level.inputs.len() - level.outputs.len(),
    })
}

/// Sets all the switches of a circuit, in order.
pub fn press(sim: &mut Sim, c: &Circuit, inputs: &[bool]) -> bool {
    let switches: Vec<(u32, bool)> = c
        .of_kind(PartKind::Switch)
        .map(|p| p.id)
        .zip(inputs.iter().copied())
        .collect();
    sim.set(&switches)
}

/// The lamps of a circuit, in order.
pub fn lamps(sim: &Sim, c: &Circuit) -> Vec<bool> {
    c.of_kind(PartKind::Lamp)
        .map(|p| sim.input(crate::Pin { part: p.id, pin: 0 }))
        .collect()
}

/// The circuit in the situation of a row: a truth table's row directly, a sequence's step
/// after replaying the ones before it.
pub fn replay(level: &Level, c: &Circuit, index: usize) -> Sim {
    let mut sim = Sim::new(c);
    let rows = rows(level);
    let first = match level.tests {
        Tests::Table(_) => index,
        Tests::Steps(_) => 0,
    };
    for row in rows.iter().take(index + 1).skip(first) {
        press(&mut sim, c, &row.inputs);
    }
    sim
}
