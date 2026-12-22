//! Per-class settings chosen by the teacher, and the presentation timings they imply.

use crate::games::GameId;
use serde::{Deserialize, Serialize};

/// Presentation speed. Slower speeds help younger or struggling students; the published
/// timings (about one item per second for spans, 3 s per n-back step) are `Normal`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Speed {
    /// About 30 % slower.
    Slow,
    /// The usual timings of the research tasks.
    #[default]
    Normal,
    /// About 30 % faster.
    Fast,
}

/// The settings of the trainer for one class. Unknown or missing fields take their default,
/// so settings saved by an older version stay readable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MemorySettings {
    /// Games the class may play, in menu order.
    pub games: Vec<GameId>,
    /// Presentation speed.
    pub speed: Speed,
    /// Trials per session for span-like games.
    pub trials: u8,
    /// Blocks per n-back session.
    pub nback_blocks: u8,
    /// Read the dual n-back letters aloud (with a voice installed on the computer; no sound
    /// is sent over the network). When off, letters are shown on screen.
    pub speak_letters: bool,
}

impl Default for MemorySettings {
    fn default() -> Self {
        Self {
            games: GameId::ALL.to_vec(),
            speed: Speed::Normal,
            trials: 14,
            nback_blocks: 3,
            speak_letters: false,
        }
    }
}

impl MemorySettings {
    /// Allowed trials per session.
    pub const TRIALS: std::ops::RangeInclusive<u8> = 6..=30;
    /// Allowed n-back blocks per session.
    pub const BLOCKS: std::ops::RangeInclusive<u8> = 1..=6;

    /// The settings with numbers clamped to their allowed ranges and games deduplicated
    /// and in menu order. The server saves only validated settings.
    pub fn validated(mut self) -> Self {
        self.trials = self
            .trials
            .clamp(*Self::TRIALS.start(), *Self::TRIALS.end());
        self.nback_blocks = self
            .nback_blocks
            .clamp(*Self::BLOCKS.start(), *Self::BLOCKS.end());
        self.games = GameId::ALL
            .into_iter()
            .filter(|g| self.games.contains(g))
            .collect();
        self
    }

    /// Whether the class may play `game`.
    pub fn allows(&self, game: GameId) -> bool {
        self.games.contains(&game)
    }

    /// Trials (or n-back blocks) in a session of `game`.
    pub fn session_length(&self, game: GameId) -> usize {
        usize::from(if game.is_nback() {
            self.nback_blocks
        } else {
            self.trials
        })
    }

    /// The timings for this speed.
    pub fn timings(&self) -> Timings {
        Timings::for_speed(self.speed)
    }
}

/// Presentation timings, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timings {
    /// A span item (digit, block, letter) stays visible this long…
    pub item_ms: u32,
    /// …followed by a blank of this long.
    pub gap_ms: u32,
    /// A pattern is visible for this long plus `pattern_per_cell_ms` per lit cell.
    pub pattern_base_ms: u32,
    /// See `pattern_base_ms`.
    pub pattern_per_cell_ms: u32,
    /// An n-back stimulus is visible this long…
    pub nback_stimulus_ms: u32,
    /// …within a step of this long (the student may answer during the whole step).
    pub nback_step_ms: u32,
    /// Time allowed to judge an operation-span equation.
    pub equation_ms: u32,
}

impl Timings {
    /// Timings for `speed`.
    pub fn for_speed(speed: Speed) -> Self {
        let normal = Timings {
            item_ms: 1000,
            gap_ms: 250,
            pattern_base_ms: 1200,
            pattern_per_cell_ms: 250,
            nback_stimulus_ms: 500,
            nback_step_ms: 3000,
            equation_ms: 6000,
        };
        let scale = |ms: u32, percent: u32| ms * percent / 100;
        let scaled = |p: u32| Timings {
            item_ms: scale(normal.item_ms, p),
            gap_ms: scale(normal.gap_ms, p),
            pattern_base_ms: scale(normal.pattern_base_ms, p),
            pattern_per_cell_ms: scale(normal.pattern_per_cell_ms, p),
            nback_stimulus_ms: scale(normal.nback_stimulus_ms, p),
            nback_step_ms: scale(normal.nback_step_ms, p),
            equation_ms: scale(normal.equation_ms, p),
        };
        match speed {
            Speed::Slow => scaled(130),
            Speed::Normal => normal,
            Speed::Fast => scaled(75),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_clamps_and_orders() {
        let s = MemorySettings {
            games: vec![GameId::Matrix, GameId::Digits, GameId::Matrix],
            trials: 200,
            nback_blocks: 0,
            ..MemorySettings::default()
        }
        .validated();
        assert_eq!(s.games, [GameId::Digits, GameId::Matrix]);
        assert_eq!((s.trials, s.nback_blocks), (30, 1));
        assert_eq!(s.session_length(GameId::NBack), 1);
        assert_eq!(s.session_length(GameId::Corsi), 30);
    }

    #[test]
    fn missing_and_unknown_fields_take_defaults() {
        let s: MemorySettings =
            serde_json::from_str(r#"{"speed":"slow","future":1}"#).expect("reads");
        assert_eq!(s.speed, Speed::Slow);
        assert_eq!(s.games.len(), GameId::ALL.len());
        assert!(Timings::for_speed(Speed::Slow).item_ms > Timings::for_speed(Speed::Fast).item_ms);
    }
}
