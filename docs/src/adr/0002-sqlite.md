# 0002 SQLite with SQLx

- Status: Accepted
- Date: 2026-12-20

## Context

Expected load: one teacher, a few hundred students, at most a few classes (~30 students each)
active at the same time, writing small records. Operations must stay minimal.

## Decision

Use **SQLite** in WAL mode, one database file on the server's disk, accessed through **SQLx**
with embedded migrations; every query is exercised by integration tests.

## Consequences

- No database server to install, secure, upgrade or pay for; tests use an in-memory database.
- Backups are a file copy (via SQLite's online backup) plus off-site encryption.
- Single writer at a time: fine at this scale (writes take microseconds), but the app must
  keep transactions short.
- Running several app instances behind a load balancer is not possible; not needed here.
- If the project ever grows to many teachers or schools, moving to PostgreSQL is a contained
  change: all SQL is in `jt-db`, and SQLx supports both.
