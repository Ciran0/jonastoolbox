//! Circuits written as short texts (used for the reference solutions), and automatic
//! placement of parts.
//!
//! One statement per part, separated by `;`: `outputs = part inputs`. Names starting a
//! level (its switch and lamp labels) are used as they are; a lamp is fed with
//! `lamp <- signal`:
//!
//! ```text
//! m = nand A B; Q <- m
//! ```

use crate::circuit::{Circuit, Pin};
use crate::geometry::{BOARD_H, BOARD_W, GRID, size};
use crate::part::PartKind;
use std::collections::HashMap;

/// A design with only the given number of switches (ids from 1) and lamps (ids after
/// them), at the left and right edges of the board.
pub fn blank(switches: usize, lamps: usize) -> Circuit {
    let mut c = Circuit::default();
    for (kind, count, x) in [
        (PartKind::Switch, switches, 40),
        (PartKind::Lamp, lamps, BOARD_W - 80),
    ] {
        for y in column(count) {
            c.add(kind, x, y);
        }
    }
    c
}

/// Tops of `count` parts spread over the height of the board.
fn column(count: usize) -> Vec<i32> {
    let n = count.max(1) as i32;
    let step = (90.min((BOARD_H - 20) / n) / GRID) * GRID;
    let top = ((BOARD_H - step * (n - 1) - 40) / 2 / GRID) * GRID;
    (0..count as i32).map(|i| top + i * step).collect()
}

/// Builds a circuit from its text. The error says which statement is wrong.
pub fn parse(text: &str, switches: &[&str], lamps: &[&str]) -> Result<Circuit, String> {
    let mut c = blank(switches.len(), lamps.len());
    let mut signals: HashMap<&str, Pin> = HashMap::new();
    for (i, name) in switches.iter().enumerate() {
        signals.insert(
            name,
            Pin {
                part: i as u32 + 1,
                pin: 0,
            },
        );
    }
    // Loops use a signal before it is defined, so wires are made at the end.
    let mut links: Vec<(&str, Pin)> = Vec::new();
    for s in text.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        if let Some((lamp, signal)) = s.split_once("<-") {
            let i = lamps
                .iter()
                .position(|l| *l == lamp.trim())
                .ok_or_else(|| format!("no such lamp: {s}"))?;
            let part = (switches.len() + i) as u32 + 1;
            links.push((signal.trim(), Pin { part, pin: 0 }));
            continue;
        }
        let (outs, rhs) = s.split_once('=').ok_or_else(|| format!("no `=`: {s}"))?;
        let mut words = rhs.split_whitespace();
        let kind = words
            .next()
            .and_then(kind_named)
            .ok_or_else(|| format!("unknown part: {s}"))?;
        let part = c.add(kind, 0, 0);
        for (pin, name) in outs.split_whitespace().enumerate() {
            if signals
                .insert(
                    name,
                    Pin {
                        part,
                        pin: pin as u8,
                    },
                )
                .is_some()
            {
                return Err(format!("defined twice: {name}"));
            }
        }
        for (pin, name) in words.enumerate() {
            links.push((
                name,
                Pin {
                    part,
                    pin: pin as u8,
                },
            ));
        }
    }
    for (name, to) in links {
        let from = *signals
            .get(name)
            .ok_or_else(|| format!("unknown signal: {name}"))?;
        if !c.connect(from, to) {
            return Err(format!("no such pin for {name}"));
        }
    }
    arrange(&mut c);
    Ok(c)
}

fn kind_named(name: &str) -> Option<PartKind> {
    Some(match name {
        "nand" => PartKind::Nand,
        "not" => PartKind::Not,
        "and" => PartKind::And,
        "or" => PartKind::Or,
        "nor" => PartKind::Nor,
        "xor" => PartKind::Xor,
        "xnor" => PartKind::Xnor,
        "mux" => PartKind::Mux,
        "half" => PartKind::HalfAdder,
        "full" => PartKind::FullAdder,
        "latch" => PartKind::Latch,
        "flipflop" => PartKind::FlipFlop,
        _ => return None,
    })
}

/// Places the parts in columns, each to the right of the parts that feed it; switches stay
/// at the left and lamps at the right.
pub fn arrange(c: &mut Circuit) {
    let mut depth: HashMap<u32, Option<usize>> = HashMap::new();
    for p in &c.parts {
        depth_of(c, p.id, &mut depth);
    }
    let level = |id: u32| depth.get(&id).copied().flatten().unwrap_or(0);
    let is_gate = |k: PartKind| !matches!(k, PartKind::Switch | PartKind::Lamp);
    let last = c
        .parts
        .iter()
        .filter(|p| is_gate(p.kind))
        .map(|p| level(p.id))
        .max()
        .unwrap_or(0);
    let step = (((BOARD_W - 120) / (last as i32 + 1)).max(100) / GRID) * GRID;
    let right = (BOARD_W - 80).max(40 + step * (last as i32 + 1));

    let mut columns: Vec<Vec<u32>> = vec![Vec::new(); last + 2];
    for p in &c.parts {
        let col = match p.kind {
            PartKind::Switch => 0,
            PartKind::Lamp => last + 1,
            _ => level(p.id).max(1),
        };
        columns[col].push(p.id);
    }
    // Switches and lamps keep their order; other columns follow the height of what feeds
    // them, which avoids most crossings.
    let mut middle: HashMap<u32, i32> = HashMap::new();
    for (i, ids) in columns.iter().enumerate() {
        let mut ids = ids.clone();
        if i > 0 && i <= last {
            ids.sort_by_key(|id| {
                let feeds: Vec<i32> = c
                    .wires
                    .iter()
                    .filter(|w| w.to.part == *id)
                    .filter_map(|w| middle.get(&w.from.part).copied())
                    .collect();
                feeds.iter().sum::<i32>() / feeds.len().max(1) as i32
            });
        }
        let x = if i > last {
            right
        } else {
            40 + step * i as i32
        };
        // Neighbouring columns are shifted, or a long wire between two parts of the same
        // height would hide behind the parts in between.
        let shift = match i {
            _ if i == 0 || i > last || ids.len() > 4 => 0,
            _ if i % 2 == 1 => -30,
            _ => 30,
        };
        for (id, y) in ids.iter().zip(column(ids.len())) {
            let y = y + shift;
            c.move_to(*id, x, y);
            if let Some(p) = c.part(*id) {
                middle.insert(*id, y + size(p.kind).1 / 2);
            }
        }
    }
}

/// Longest path from a switch, ignoring the wires that close a loop. `None` in the map:
/// being computed.
fn depth_of(c: &Circuit, id: u32, depth: &mut HashMap<u32, Option<usize>>) -> usize {
    if let Some(d) = depth.get(&id) {
        return d.unwrap_or(0);
    }
    depth.insert(id, None);
    let feeds: Vec<u32> = c
        .wires
        .iter()
        .filter(|w| w.to.part == id)
        .map(|w| w.from.part)
        .collect();
    let d = feeds
        .into_iter()
        .map(|f| depth_of(c, f, depth) + 1)
        .max()
        .unwrap_or(0);
    depth.insert(id, Some(d));
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_netlist_with_a_loop() {
        let c = parse("p = nand A q; q = nand B p; Q <- p", &["A", "B"], &["Q"]).expect("parses");
        assert_eq!((c.parts.len(), c.wires.len()), (5, 5));
        assert_eq!(c.validate(), Ok(()));
    }

    #[test]
    fn mistakes_are_explained() {
        for bad in ["x = foo A", "x = not Z", "Z <- A", "x not A", "x = not A A"] {
            assert!(parse(bad, &["A"], &["Q"]).is_err(), "{bad}");
        }
    }

    #[test]
    fn arranged_parts_do_not_overlap() {
        let mut c = parse(
            "a = not A; b = not B; c = and a b; d = or c A; Q <- d",
            &["A", "B"],
            &["Q"],
        )
        .expect("parses");
        c.add(PartKind::Nand, 0, 0);
        arrange(&mut c);
        for (i, p) in c.parts.iter().enumerate() {
            for q in &c.parts[i + 1..] {
                let apart = (p.x - q.x).abs() >= 60 || (p.y - q.y).abs() >= 40;
                assert!(apart, "{p:?} {q:?}");
            }
        }
    }
}
