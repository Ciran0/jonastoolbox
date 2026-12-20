# 0006 Teacher-managed accounts without email

- Status: Accepted
- Date: 2026-12-20

## Context

Students are minors; many have no school email or should not have to give a personal one.
The teacher must control who has access. Data must be minimal.

## Decision

- No sign-up. The teacher account is created by a CLI command on the server; student accounts
  are created by the teacher in the app (individually or in bulk from a list of names).
- Login with username + password; first passwords are generated and printed on login cards;
  students change them at first login; the teacher resets forgotten passwords.
- Store only a display name (first name + initial), never email, birth date or full name.
- Two roles, `teacher` and `student`; classes have an owner so more teachers can be added later.
- Server-side sessions with Argon2id password hashes.

Rejected: Google/Microsoft school SSO for now (depends on the school's tenant and adds a third
party; can be added later as an extra login method), email-based password reset (no emails).

## Consequences

- Simple and private; works on any device without accounts elsewhere.
- Forgotten passwords go through the teacher (a reset button and a new card).
- If the school later wants SSO, it is an additional authentication method mapped onto existing
  users, not a redesign.
