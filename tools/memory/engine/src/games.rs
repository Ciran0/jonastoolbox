//! The games and their fixed parameters.

use serde::{Deserialize, Serialize};

/// A game of the trainer. The serialized names are stored in activity records and class
/// settings: never rename them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GameId {
    /// Digits are shown one by one; type them back in the same order.
    Digits,
    /// Same, but type them back in reverse order (needs manipulation, not only storage).
    DigitsBackward,
    /// Blocks light up one by one; tap them in the same order (visuospatial span).
    Corsi,
    /// Same, tapping in reverse order.
    CorsiBackward,
    /// Some cells of a grid light up together; click the same cells (visual patterns).
    Matrix,
    /// Squares appear one by one; press when the position is the same as *n* steps back.
    NBack,
    /// Each step shows a position and a letter; watch both streams for *n*-back matches.
    DualNBack,
    /// Judge simple equations while remembering the letter shown after each one, then
    /// recall the letters in order (complex span: storage while processing).
    OperationSpan,
}

/// How a game is played, which decides the shape of its trials and answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameKind {
    /// Recall a sequence of digits.
    DigitSequence,
    /// Recall a sequence of Corsi blocks.
    BlockSequence,
    /// Recall a set of grid cells.
    Pattern,
    /// Monitor a stream for n-back matches (one or two modalities).
    NBack {
        /// Positions and letters (true) or positions only.
        dual: bool,
    },
    /// Judge equations and recall letters.
    OperationSpan,
}

impl GameId {
    /// Every game, in menu order.
    pub const ALL: [GameId; 8] = [
        GameId::Digits,
        GameId::DigitsBackward,
        GameId::Corsi,
        GameId::CorsiBackward,
        GameId::Matrix,
        GameId::NBack,
        GameId::DualNBack,
        GameId::OperationSpan,
    ];

    /// The stable id, as stored (e.g. `"digits-backward"`).
    pub fn as_str(self) -> &'static str {
        match self {
            GameId::Digits => "digits",
            GameId::DigitsBackward => "digits-backward",
            GameId::Corsi => "corsi",
            GameId::CorsiBackward => "corsi-backward",
            GameId::Matrix => "matrix",
            GameId::NBack => "n-back",
            GameId::DualNBack => "dual-n-back",
            GameId::OperationSpan => "operation-span",
        }
    }

    /// The game with this stable id.
    pub fn parse(id: &str) -> Option<GameId> {
        GameId::ALL.into_iter().find(|g| g.as_str() == id)
    }

    /// How the game is played.
    pub fn kind(self) -> GameKind {
        match self {
            GameId::Digits | GameId::DigitsBackward => GameKind::DigitSequence,
            GameId::Corsi | GameId::CorsiBackward => GameKind::BlockSequence,
            GameId::Matrix => GameKind::Pattern,
            GameId::NBack => GameKind::NBack { dual: false },
            GameId::DualNBack => GameKind::NBack { dual: true },
            GameId::OperationSpan => GameKind::OperationSpan,
        }
    }

    /// Whether the answer is the sequence in reverse order.
    pub fn is_backward(self) -> bool {
        matches!(self, GameId::DigitsBackward | GameId::CorsiBackward)
    }

    /// Lowest level.
    pub fn min_level(self) -> u8 {
        match self.kind() {
            GameKind::NBack { .. } => 1,
            _ => 2,
        }
    }

    /// Highest level. Spans stop where even trained adults rarely go; Corsi sequences use
    /// each of the nine blocks at most once.
    pub fn max_level(self) -> u8 {
        match self.kind() {
            GameKind::DigitSequence => 14,
            GameKind::BlockSequence => 9,
            GameKind::Pattern => 24,
            GameKind::NBack { .. } => 9,
            GameKind::OperationSpan => 9,
        }
    }

    /// Level of a student's very first session: easy enough to succeed at once (typical
    /// adolescent spans are around 6 digits forward and 4-5 backward).
    pub fn first_level(self) -> u8 {
        match self.kind() {
            GameKind::DigitSequence | GameKind::BlockSequence | GameKind::Pattern => 3,
            GameKind::NBack { .. } => 1,
            GameKind::OperationSpan => 2,
        }
    }

    /// Whether the game is an n-back (sessions are made of blocks rather than trials).
    pub fn is_nback(self) -> bool {
        matches!(self.kind(), GameKind::NBack { .. })
    }
}

/// Centres of the nine Corsi blocks on a 100 × 75 board, in an irregular arrangement like
/// the original apparatus (positions are original to this project).
pub const CORSI_BLOCKS: [(u8, u8); 9] = [
    (14, 12),
    (52, 8),
    (84, 18),
    (30, 32),
    (66, 36),
    (10, 52),
    (44, 56),
    (88, 52),
    (62, 66),
];

/// The letters of the dual n-back (consonants that are hard to confuse when read aloud).
pub const NBACK_LETTERS: [char; 8] = ['C', 'H', 'K', 'L', 'Q', 'R', 'S', 'T'];

/// The letters of the operation span (the twelve consonants of the automated OSPAN).
pub const OSPAN_LETTERS: [char; 12] = ['F', 'H', 'J', 'K', 'L', 'N', 'P', 'Q', 'R', 'S', 'T', 'Y'];

/// Positions of the n-back grid: the eight cells around the centre of a 3 × 3 grid
/// (index 0-8 of the grid, centre 4 excluded).
pub const NBACK_CELLS: [u8; 8] = [0, 1, 2, 3, 5, 6, 7, 8];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip_and_match_serde() {
        for g in GameId::ALL {
            assert_eq!(GameId::parse(g.as_str()), Some(g));
            let json = serde_json::to_string(&g).expect("serializes");
            assert_eq!(json, format!("\"{}\"", g.as_str()));
            assert!(g.min_level() <= g.first_level() && g.first_level() <= g.max_level());
        }
        assert_eq!(GameId::parse("nope"), None);
    }
}
