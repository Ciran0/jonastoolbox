# Data model

SQLite, accessed only through `jt-db`. Migrations live in `migrations/`, are embedded in the
binary with `sqlx::migrate!` and run automatically at startup. Migrations are **never edited
after they are released**; changes are new migrations.

## Core tables

All timestamps are `INTEGER` Unix seconds (UTC); the UI formats them in the browser's
language. The authoritative schema is `migrations/`; this page explains it.

```text
users
  id               INTEGER PK
  username         TEXT UNIQUE NOT NULL      -- login, e.g. "lea.d" (generated, editable)
  display_name     TEXT NOT NULL             -- "Léa D." : first name + initial, nothing more
  role             TEXT NOT NULL             -- 'teacher' | 'student'
  password_hash    TEXT NOT NULL             -- Argon2id PHC string
  must_change_pw   INTEGER NOT NULL          -- 1 after creation or reset by the teacher
  is_active        INTEGER NOT NULL          -- deactivated accounts cannot sign in
  created_at, updated_at, last_login_at

classes
  id               INTEGER PK
  owner_id         INTEGER FK users(id)      -- the teacher who manages the class
  name             TEXT NOT NULL             -- "2e B informatique"
  school_year      TEXT NOT NULL             -- "2026-2027"
  archived_at      TEXT NULL

class_members                                -- many-to-many: a student may be in several classes
  class_id         FK classes(id)
  student_id       FK users(id)
  PK (class_id, student_id)

class_tools                                  -- which tools a class can open, with settings
  class_id         FK classes(id)
  tool_id          TEXT NOT NULL             -- ToolId, e.g. "typing"
  enabled          INTEGER NOT NULL
  settings         TEXT NOT NULL DEFAULT '{}' -- JSON, validated by the tool's settings schema
  PK (class_id, tool_id)

activity_records                             -- append-only progress events, all tools
  id               INTEGER PK
  user_id          FK users(id)
  tool_id          TEXT NOT NULL
  kind             TEXT NOT NULL             -- tool-defined, e.g. "lesson_completed"
  payload          TEXT NOT NULL             -- JSON of a versioned, typed Rust struct
  score            REAL NULL                 -- optional normalized number for quick queries
  duration_ms      INTEGER NULL
  created_at       TEXT NOT NULL
  INDEX (user_id, tool_id, created_at)

sessions                                     -- token_hash (SHA-256) PK, user_id FK, created_at,
                                             -- expires_at; deleted on logout / password reset
audit_log                                    -- teacher actions: account created, password reset,
                                             -- tool access changed, data exported/deleted
```

Tools that need relational state add their own tables, prefixed with the tool id, for example
`circuits_saved_designs` or `gdscript_exercise_state`.

## Rules encoded in `jt-core`

- A student can use tool *T* if they are active and at least one of their non-archived classes
  has *T* enabled.
- A teacher can manage a class only if they own it.
- Usernames are lowercase ASCII, unique, generated from the display name with a numeric suffix
  on collision.

These are pure functions with unit tests; `jt-db` loads the data, `jt-core` decides.

## Typed activity payloads

Each tool defines its payloads as Rust types and never writes raw JSON by hand:

```rust
/// Recorded when a student finishes a typing lesson.
#[derive(Serialize, Deserialize)]
#[serde(tag = "v")]
pub enum LessonCompleted {
    #[serde(rename = "1")]
    V1 { lesson_id: String, wpm: f32, accuracy: f32, errors_by_key: BTreeMap<char, u32> },
}
```

The version tag lets old records stay readable when a tool evolves.

## End of school year

Classes are archived, not deleted. The teacher can export a student's data (JSON) and delete
students in bulk; deleting a user deletes their records (`ON DELETE CASCADE`). See
[retention](security-privacy.md#retention).
