# Accounts, security and privacy

Students are minors. Their data is protected by the GDPR. The school has agreed to the app as
a personal teacher tool used in Jonas' own classes; the "What is stored" section below is the
description to give if anyone asks what the app keeps.

Last security review: 2027-01-02, before the first release
([results](#review-of-2027-01-02); the previous one: [2026-12-23](#review-of-2026-12-23)).

## Accounts

- **No public sign-up.** The teacher account is created once from the command line
  (`jt-server create-teacher`). Student accounts are created by the teacher, by pasting a list
  of names into a class.
- **No email addresses for students.** Login is a username + password. The teacher prints
  login cards (a print-optimized page) to hand out in class.
- Generated first passwords are easy to type (three short words and a number). Students must
  replace them at first login (`must_change_pw`): until then, every server function except
  the password change refuses them. The teacher can reset a password at any time; a reset
  also ends that student's sessions.
- Chosen passwords have 8 characters or more, differ from the username and are not among the
  first guesses (`azertyuiop`, `motdepasse`…, see `jt-core/src/password.rs`).
- Accounts can be deactivated without being deleted.

## Authentication and sessions

- Passwords are hashed with **Argon2id** (OWASP parameters); never logged, never shown again.
  At most four are computed at once, so a flood of logins cannot exhaust the memory.
- The cookie holds a random 256-bit token and is `HttpOnly`, `Secure`, `SameSite=Lax`; the
  database stores only its SHA-256 hash.
- **Shared computers**: the cookie disappears when the browser closes; a session ends after
  **2 hours** without use, and in any case after 12 hours (`JT_SESSION_HOURS`); pages are
  never cached, so the *Back* button shows nothing after signing out. A browser set to
  "continue where I left off" may keep the cookie: students should still sign out.
- Changing a password signs the user out everywhere else.
- **Login attempts** are limited to 5 failures per username and 100 per address in 15 minutes
  (a whole school shares one address). They are counted before the password is checked, so
  parallel guesses do not slip past. Unknown usernames take as long as known ones, so the
  timing does not reveal who has an account. Accepted trade-off: someone who knows a username
  can block it for 15 minutes; the counters are in memory, so a restart clears them.
- State-changing requests are protected against other sites by the `SameSite` cookie and an
  `Origin` check (CSRF).

## Authorization

Every server function and route checks role and tool access on the server
(see [Architecture › Access control](architecture.md#access-control)). The rules are covered
by a permission matrix test (`crates/jt-services/tests/permissions.rs`).

## Hostile input

- Request bodies are limited to 256 KB by the app (1 MB by Caddy).
- A user can save at most 300 records per hour and 20 MB in total in each tool, so a script
  can fill neither the disk nor the memory.
- Heavy checks (programs, drawings) run at most four at once and **one per user**, so one
  student cannot slow the site down for the class. A place is given back when the work ends,
  even if the browser has left.
- Scores are computed on the server from the raw answers, never taken from the browser.
- **Student programs** (GDScript tool) are interpreted, never executed natively: they have no
  access to files, the network or the database. Time, memory, output and recursion are
  bounded ([limits](tools/gdscript.md#limits)), and `tools/gdscript/engine/tests/hostile.rs`
  tries to break them.
- **Students' pages** (HTML and CSS tool) are read and drawn by our own code on the server, with
  limits on everything ([limits](tools/css.md#engine-jt-css-engine)); `tools/css/engine/tests/hostile.rs`
  tries to break them. In a browser, they are shown in a sandboxed `<iframe>` where nothing
  runs or loads: a student cannot attack the teacher who looks at their work.
- A **Content-Security-Policy** with a nonce per page lets only the app's own scripts run.
  Pages cannot be shown inside another site (`X-Frame-Options`, `frame-ancestors`).
- SQL uses bound parameters only; the few generated queries are marked and explained in
  `jt-db`.

## What is stored

| Data | Why | Who sees it |
|---|---|---|
| Display name (first name + initial) | Identify the student to the teacher | Teacher, the student |
| Username, password hash | Login | Nobody can read the password |
| Class membership | Tool access | Teacher |
| Activity records (scores, durations, answers, saved work) | Progress tracking | Teacher, the student |
| Session token hash, start and last use; last login time | Keep users signed in, spot inactive accounts | Teacher (last login only) |
| Audit log of teacher actions (ids, class names; no student names) | Know what was changed and when | Server admin |
| Server logs: errors, refused logins and refused submissions, with numeric user ids | Security, debugging | Server admin |

Not stored: email, birth date, full surname, photos, location, device fingerprints. The app
does not log visited pages or IP addresses (addresses are only counted in memory for the
login limit).

## No third parties

- No analytics, no trackers, no ads, no external fonts or CDNs: every asset is served by the
  app. Only strictly necessary cookies are used (session, language), so no cookie banner is
  needed.
- Hosting is in the EU, and so will be the off-site backups (see [Hosting](hosting.md)).
- No AI or external API receives student data.

## Retention

- At the end of each school year the teacher archives classes, exports what is worth keeping
  and deletes the accounts of students who leave, one by one from the class page. (Deleting a
  whole class at once is on the [roadmap](roadmap.md).)
- A student (or parent) request for access or deletion is handled from the class page:
  *Exporter* / *Supprimer*. Both actions are recorded in the audit log, by id.
- Deleting a student deletes all their records; SQLite overwrites the freed space
  (`secure_delete`). Backups roll over (30 daily, 12 monthly), so deleted data disappears
  from them within a year; this is stated in the information given to the school.

## The database and the server

- **The database is not reachable from the internet.** SQLite is a file, not a network
  service: there is no database port. The file is in a folder only the app's own user (and
  root) can open, is never under the folder of public files, and the app container itself
  publishes no port. The only services exposed are SSH (22) and Caddy (80, 443), enforced by
  two firewalls (Hetzner's and `ufw`).
- SSH accepts keys only, no root login. The deploy key can only run the deploy script.
  Security updates install automatically.
- Containers run as a non-root user, without Linux capabilities, on a read-only file system,
  with bounded memory. Production, staging and dev have separate networks and folders.
- Staging and dev contain invented students only, never copies of production.
- Secrets (deploy key, backup password) live on the server and in GitHub Actions secrets,
  never in the repository. GitHub's secret scanning and push protection are on.
- `cargo-deny` refuses dependencies with known vulnerabilities, on every pull request and
  every week (`audit.yml`).

## Before real students use it

- [x] Hardened server settings applied (2027-01-01).
- [ ] Off-site backups running, **and one restore tested** (runbook section 6).
- [ ] An uptime check that sends an email.
- [ ] Teacher password long, unique and in a password manager.
- [ ] GitHub and Hetzner accounts protected by two-factor authentication: whoever controls
      them controls the server.
- [ ] The school has the "What is stored" and "Retention" sections in writing.

## Review of 2027-01-02

Scope: every server function and its access check, what each tool accepts from students, the
workflows, staging seen from outside, the live server (ports, SSH, updates, files compared
with the repository). Fixed in the same change, except where noted.

| Severity | Finding |
|---|---|
| Medium | A script that sent heavy work and disconnected got past the limit of four computations at once; one student could also take all four places |
| Medium | The size of a student's saved work had no limit, and all of it is read at each visit |
| Medium | "Remove from class" left an account in no class: nobody could find, export or delete it any more. The button is gone; *Supprimer* deletes the account |
| Low | The release workflow pasted the tag name into a shell command |
| Low | Nothing updated Caddy, the only program exposed to the internet. Now a monthly step of the runbook (Routine operations); **to do before the release** |

Nothing found in: access checks, sessions, passwords, SQL, scripts in pages, files served.

## Review of 2026-12-23

Scope: all server code, the four tools' server functions, workflows, and the live server
(ports, permissions, SSH, firewall). Everything below is fixed in the same change.

| Severity | Finding |
|---|---|
| High | A student's GDScript program could crash the server for everyone (endless string growth, very deep nesting, a huge `for`) |
| High | No limit on request size: one large request could exhaust the memory |
| Medium | Many login attempts sent at the same time bypassed the limit, and could exhaust the memory |
| Medium | The session cookie survived closing the browser, and the documented idle timeout did not exist |
| Medium | Changing a password did not sign out other sessions |
| Medium | A first password (printed on a card) gave access to server functions without being changed |
| Medium | No Content-Security-Policy; pages could be cached by the browser |
| Low | Login timing revealed which usernames exist; mistyped usernames (sometimes a password) were logged |
| Low | No limit on the number of saved records |
| Low | Containers shared one network, without memory limits; data folders were readable by other server users |
| Low | Release workflows used third-party actions by movable tag |

Not covered: an independent penetration test, and the off-site backups, which do not exist yet.
