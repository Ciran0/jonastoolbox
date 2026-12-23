-- Idle timeout: when each session was last used (docs/src/security-privacy.md).
-- Sessions opened before this migration count as idle, so everybody signs in once more.
ALTER TABLE sessions ADD COLUMN last_seen_at INTEGER NOT NULL DEFAULT 0;
