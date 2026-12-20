-- Core schema of JonasToolbox. See docs/src/data-model.md.
-- Timestamps are unix seconds (INTEGER). Released migrations are never edited.

CREATE TABLE users (
    id              INTEGER PRIMARY KEY,
    username        TEXT    NOT NULL UNIQUE,
    display_name    TEXT    NOT NULL,
    role            TEXT    NOT NULL CHECK (role IN ('teacher', 'student')),
    password_hash   TEXT    NOT NULL,
    must_change_pw  INTEGER NOT NULL DEFAULT 1,
    is_active       INTEGER NOT NULL DEFAULT 1,
    created_at      INTEGER NOT NULL,
    updated_at      INTEGER NOT NULL,
    last_login_at   INTEGER
);

CREATE TABLE classes (
    id              INTEGER PRIMARY KEY,
    owner_id        INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name            TEXT    NOT NULL,
    school_year     TEXT    NOT NULL,
    archived_at     INTEGER,
    created_at      INTEGER NOT NULL
);
CREATE INDEX classes_owner ON classes(owner_id);

CREATE TABLE class_members (
    class_id        INTEGER NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    student_id      INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    PRIMARY KEY (class_id, student_id)
);
CREATE INDEX class_members_student ON class_members(student_id);

CREATE TABLE class_tools (
    class_id        INTEGER NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    tool_id         TEXT    NOT NULL,
    enabled         INTEGER NOT NULL,
    settings        TEXT    NOT NULL DEFAULT '{}',
    PRIMARY KEY (class_id, tool_id)
);

CREATE TABLE activity_records (
    id              INTEGER PRIMARY KEY,
    user_id         INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    tool_id         TEXT    NOT NULL,
    kind            TEXT    NOT NULL,
    payload         TEXT    NOT NULL,
    score           REAL,
    duration_ms     INTEGER,
    created_at      INTEGER NOT NULL
);
CREATE INDEX activity_user_tool_time ON activity_records(user_id, tool_id, created_at);

CREATE TABLE sessions (
    token_hash      TEXT    PRIMARY KEY,   -- SHA-256 of the cookie token, base64url
    user_id         INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at      INTEGER NOT NULL,
    expires_at      INTEGER NOT NULL
);
CREATE INDEX sessions_user ON sessions(user_id);

CREATE TABLE audit_log (
    id              INTEGER PRIMARY KEY,
    actor_id        INTEGER REFERENCES users(id) ON DELETE SET NULL,
    action          TEXT    NOT NULL,      -- e.g. 'student.created', 'tool_access.changed'
    details         TEXT    NOT NULL DEFAULT '{}',
    created_at      INTEGER NOT NULL
);
