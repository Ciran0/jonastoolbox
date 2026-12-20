# Accounts, security and privacy

Students are minors. Their data is protected by the GDPR, and the school (as data controller)
may have its own rules. **Before real students use the app, check with the school's data
protection officer** and describe what is stored using the "What is stored" section below.

## Accounts

- **No public sign-up.** The teacher account is created once from the command line
  (`jt-server create-teacher`). Student accounts are created by the teacher, one by one or by
  pasting a list of names into a class.
- **No email addresses for students.** Login is a username + password. The teacher prints
  login cards (PDF generated with Typst) to hand out in class.
- Generated first passwords are easy to type (e.g. three short words). Students must change
  them at first login (`must_change_pw`). The teacher can reset a password at any time; a reset
  also ends that student's active sessions.
- Accounts can be deactivated without being deleted.

## Authentication and sessions

- Passwords hashed with **Argon2id** (OWASP parameters); never logged, never shown again.
- Server-side sessions; the cookie holds only a random id and is `HttpOnly`, `Secure`,
  `SameSite=Lax`. Sessions expire after inactivity (students: a few hours; teacher: shorter
  idle timeout plus explicit logout).
- Login rate limited per IP and per username to slow guessing.
- Server functions are POST requests protected by the SameSite cookie and an Origin check
  (CSRF).

## Authorization

Every server function and route checks role and tool access on the server
(see [Architecture › Access control](architecture.md#access-control)). The permission matrix
is covered by automated tests.

## What is stored

| Data | Why | Who sees it |
|---|---|---|
| Display name (first name + initial) | Identify the student to the teacher | Teacher, the student |
| Username, password hash | Login | Nobody can read the password |
| Class membership | Tool access | Teacher |
| Activity records (scores, durations, answers, saved work) | Progress tracking | Teacher, the student |
| Session id, last login time | Keep users signed in, spot inactive accounts | Teacher (last login only) |
| Server logs (IP, path, status), kept 14 days | Security, debugging | Server admin |

Not stored: email, birth date, full surname, photos, location, device fingerprints.

## No third parties

- No analytics, no trackers, no ads, no external fonts or CDNs: every asset is served by the
  app. Only a strictly necessary session cookie is used, so no cookie banner is needed.
- Hosting and backups are in the EU (see [Hosting](hosting.md)).
- No AI or external API receives student data.

## Retention

- At the end of each school year the teacher archives classes; student accounts and their
  records are deleted when they leave (bulk action), after an optional JSON export.
- A student (or parent) request for access or deletion is handled from the student's page:
  *Export data* / *Delete account*. Both actions are recorded in the audit log.
- Backups roll over (e.g. 30 daily, 12 monthly), so deleted data disappears from backups within
  a bounded time; this is stated in the information given to the school.

## Server security

- SSH keys only, no root login, firewall open only on 22/80/443, automatic security updates.
- The app runs as a non-root user in a minimal container; the SQLite file lives on a mounted
  volume readable only by that container.
- Secrets (`SESSION_SECRET`, deploy SSH key, backup password) live in the server's `.env` file
  and in GitHub Actions secrets, never in the repository.
- `cargo-deny` in CI blocks dependencies with known vulnerabilities.
