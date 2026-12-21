//! A student's results per game, computed from their sessions.
//!
//! Shared by the student's game menu, the teacher's class table and the progress grid
//! summary, so all three always agree.

use crate::records::Played;
use jt_memory_engine::GameId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How many recent sessions the history keeps.
pub const HISTORY: usize = 30;

/// Results in one game.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GameStats {
    /// Sessions played.
    pub sessions: u32,
    /// Highest level ever passed.
    pub best_level: u8,
    /// Best level of the first session (to show progress).
    pub first_best: u8,
    /// Level the next session starts at.
    pub next_level: u8,
    /// Mean accuracy of the last session.
    pub last_accuracy: f64,
    /// Total playing time, in milliseconds.
    pub practice_ms: u64,
    /// Unix time of the last session.
    pub last_at: Option<i64>,
    /// Best level of each of the last [`HISTORY`] sessions, oldest first, with its time.
    pub history: Vec<(i64, u8)>,
}

/// Everything known about one student's training.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StudentProgress {
    /// Results per game played.
    pub games: BTreeMap<GameId, GameStats>,
    /// The game of the most recent session.
    pub last_game: Option<GameId>,
}

impl StudentProgress {
    /// Builds the progress from sessions, oldest first.
    pub fn from_sessions(sessions: &[Played]) -> Self {
        let mut p = StudentProgress::default();
        for s in sessions {
            let g = p.games.entry(s.game).or_default();
            if g.sessions == 0 {
                g.first_best = s.best_level;
            }
            g.sessions += 1;
            g.best_level = g.best_level.max(s.best_level);
            g.next_level = s.final_level;
            g.last_accuracy = s.accuracy;
            g.practice_ms += u64::from(s.duration_ms);
            g.last_at = Some(s.at);
            g.history.push((s.at, s.best_level));
            if g.history.len() > HISTORY {
                g.history.remove(0);
            }
            p.last_game = Some(s.game);
        }
        p
    }

    /// The level the next session of `game` starts at (from the last session).
    pub fn next_level(&self, game: GameId) -> Option<u8> {
        self.games.get(&game).map(|g| g.next_level)
    }

    /// Total playing time over all games, in milliseconds.
    pub fn practice_ms(&self) -> u64 {
        self.games.values().map(|g| g.practice_ms).sum()
    }

    /// Unix time of the last session of any game.
    pub fn last_at(&self) -> Option<i64> {
        self.games.values().filter_map(|g| g.last_at).max()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn played(game: GameId, best: u8, next: u8, at: i64) -> Played {
        Played {
            game,
            final_level: next,
            best_level: best,
            accuracy: 0.5,
            duration_ms: 60_000,
            at,
        }
    }

    #[test]
    fn progress_tracks_each_game() {
        let p = StudentProgress::from_sessions(&[
            played(GameId::Digits, 4, 5, 10),
            played(GameId::Corsi, 3, 3, 20),
            played(GameId::Digits, 6, 6, 30),
            played(GameId::Digits, 5, 5, 40),
        ]);
        let d = &p.games[&GameId::Digits];
        assert_eq!(
            (d.sessions, d.best_level, d.first_best, d.next_level),
            (3, 6, 4, 5)
        );
        assert_eq!(d.history, [(10, 4), (30, 6), (40, 5)]);
        assert_eq!(p.last_game, Some(GameId::Digits));
        assert_eq!(p.next_level(GameId::Corsi), Some(3));
        assert_eq!(p.next_level(GameId::Matrix), None);
        assert_eq!(p.practice_ms(), 240_000);
        assert_eq!(p.last_at(), Some(40));
    }

    #[test]
    fn history_is_bounded() {
        let many: Vec<_> = (0..50).map(|i| played(GameId::NBack, 2, 2, i)).collect();
        let p = StudentProgress::from_sessions(&many);
        assert_eq!(p.games[&GameId::NBack].history.len(), HISTORY);
        assert_eq!(p.games[&GameId::NBack].history[0].0, 20);
    }
}
