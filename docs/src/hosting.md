# Hosting and operations

## Recommendation: one small EU VPS

| Item | Choice | Approx. cost |
|---|---|---|
| Server | Hetzner Cloud, smallest shared x86 instance (2 vCPU, 4 GB RAM), Germany or Finland | €4-6 / month |
| Server snapshots | Hetzner backups option (+20 %) | ~€1 / month |
| Off-site backups | Hetzner Storage Box or S3-compatible object storage in the EU | ~€1-4 / month |
| Domain | Any EU registrar (e.g. `jonastoolbox.be`) | ~€10 / year |
| TLS certificates | Let's Encrypt via Caddy | free |
| **Total** | | **≈ €7-10 / month** |

Why this and not a platform-as-a-service:

- **GDPR**: an EU company with data centres in the EU is the simplest story to tell a school
  about minors' data. Many PaaS offers are US companies, which adds transfer questions.
- **Fits the app**: a Rust binary with SQLite needs a persistent disk and very little CPU;
  a VPS gives both for the price of a coffee. A few hundred students is far below its limits.
- **No lock-in**: it is just Docker Compose; it moves to Scaleway or OVH (France) or to a
  school server unchanged.

Equivalent EU alternatives: Scaleway, OVHcloud, Infomaniak. A school-provided server also
works if the IT department allows Docker and opening ports 80/443.

## Server layout

```text
/srv/jonastoolbox/
├── docker-compose.yml   # services: caddy, app (production), app-staging
├── Caddyfile            # <domain> → app:3000, staging.<domain> → app-staging:3000
├── .env                 # production secrets (not in git)
├── .env.staging
├── data/                # prod.sqlite (+ WAL files)  — mounted into the app container
├── data-staging/
└── backup.sh            # called by cron
```

`deploy/` in the repository holds the versioned templates of these files.

## Setting up the server (one time)

1. Create the VPS with an SSH key; create users `admin` (sudo) and `deploy` (docker only).
2. Disable password and root SSH login; enable `ufw` (22, 80, 443) and `unattended-upgrades`.
3. Install Docker Engine + Compose plugin.
4. Point the domain's DNS (A/AAAA records for `@` and `staging`) to the VPS.
5. Copy `deploy/` to `/srv/jonastoolbox`, fill the `.env` files, `docker compose up -d`.
6. Create the teacher account:
   `docker compose exec app jt-server create-teacher --username jonas`.
7. Add the GitHub secrets (see [CI/CD](ci-cd.md#secrets-github--settings--secrets)).

A step-by-step runbook with exact commands will live in `deploy/RUNBOOK.md`.

## Backups

- **Nightly**: `sqlite3 prod.sqlite ".backup /tmp/snapshot.sqlite"` (consistent copy while the
  app runs), then `rustic backup` to off-site EU storage, encrypted with a password kept outside
  the server (password manager). Retention: 30 daily, 12 monthly.
- **Before every production deploy**: an extra snapshot (done by `release.yml`).
- **Restore test** every term: restore the latest backup into staging and check it starts.
  A backup that has never been restored is not a backup.

## Monitoring

- Docker restarts the app if it crashes; the deploy job checks `/health`.
- An external uptime check (e.g. a free uptime monitoring service, or a scheduled GitHub
  Action calling `/health`) sends an email if the site is down.
- Logs: `docker compose logs app`, JSON lines, rotated, kept 14 days.

## Local development

No Docker needed on the development PC:

```sh
cargo leptos watch        # http://127.0.0.1:3000, hot reload, local SQLite in ./data/dev.sqlite
cargo xtask seed          # fills the dev database with a teacher, classes and fake students
```
