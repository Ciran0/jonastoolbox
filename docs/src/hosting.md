# Hosting and operations

## One small EU VPS

| Item | Choice (live since 2026-12-21) | Cost (VAT incl.) |
|---|---|---|
| Server | Hetzner Cloud **CAX11**: 2 ARM cores, 4 GB RAM, 40 GB disk, Falkenstein (DE) | €7.25 / month |
| Public IPv4 | needed so every network can reach the site (IPv6 is free) | ≈ €0.60 / month |
| DNS and firewall | Hetzner DNS zone and cloud firewall | free |
| Off-site backups | Hetzner Storage Box (EU), **to add before real student data** | ≈ €3.90 / month (BX11, VAT included) |
| Server snapshots | Hetzner backups option (+20 %), optional once real data exists | ≈ €1.45 / month |
| Domain | `jonastoolbox.be`, registered at OVH | ≈ €10 / year |
| TLS certificates | Let's Encrypt via Caddy | free |
| **Total** | now ≈ €8 / month; with off-site backups ≈ €12-14 / month | |

The cheaper x86 type (CX23) was out of stock when the server was created, so the server is
ARM and the image is built for `linux/arm64` (ADR [0007](adr/0007-arm-server-cli.md)). The
exact addresses, names and state are in the runbook's
[current infrastructure](https://github.com/Ciran0/jonastoolbox/blob/main/deploy/RUNBOOK.md#current-infrastructure) table.

Why this and not a platform-as-a-service:

- **GDPR**: an EU company with data centres in the EU is the simplest story to tell a school
  about minors' data. Many PaaS offers are US companies, which adds transfer questions.
- **Fits the app**: a Rust binary with SQLite needs a persistent disk and very little CPU;
  a VPS gives both for the price of a coffee. A few hundred students is far below its limits.
- **No lock-in**: it is just Docker Compose; it moves to Scaleway or OVH (France) or to a
  school server unchanged.

Equivalent EU alternatives: Scaleway, OVHcloud, Infomaniak. A school-provided server also
works if the IT department allows Docker and opening ports 80/443.

## Environments

| Environment | Where | Deployed | Data |
|---|---|---|---|
| **local** | the development PC, `cargo leptos watch` | continuously (hot reload) | `data/dev.sqlite`, seeded with fake data |
| **dev** | `dev.jonastoolbox.be` | manually, any branch (*Run workflow* on `deploy-dev`) | fake data, may be reset at any time |
| **staging** | `staging.jonastoolbox.be` | automatically, every merge to `main` | fake data only |
| **production** | `jonastoolbox.be` | on a version tag `vX.Y.Z` | real students |

All three hosted environments run on the same VPS as separate containers with separate
databases, networks and settings. The image deployed to production is the exact image tested on staging.
`dev` and `staging` show a coloured banner with the environment name and are excluded from
search engines; they never contain real student data.

## Server layout

```text
/srv/jonastoolbox/
├── docker-compose.yml   # services: caddy, app-prod, app-staging, app-dev
├── Caddyfile            # jonastoolbox.be → app-prod, staging.… → app-staging, dev.… → app-dev
├── env/prod.env         # settings per environment (not in git)
├── env/staging.env
├── env/dev.env
├── data/prod/           # jonastoolbox.sqlite (+ WAL files), mounted into app-prod only
├── data/staging/
├── data/dev/
├── backups/             # latest consistent copy of prod (uploaded by rustic)
├── tags.env             # image tag running in each environment (written by deploy.sh)
├── deploy.sh            # deploy <env> <tag>: pull, restart, health check, rollback
├── ssh-deploy.sh        # forced command of the CI deploy key
└── backup.sh            # nightly cron + before each production deploy
```

`deploy/` in the repository holds the versioned templates of these files.

## Setting up the server

Everything is scripted from the admin PC (`hcloud`, `ssh`, `gh`), so a person or an AI agent
on that PC can rebuild the server from this repository:

1. `hcloud` creates the SSH key entry, the cloud firewall and the server, passing
   [`deploy/cloud-init.yml`](https://github.com/Ciran0/jonastoolbox/blob/main/deploy/cloud-init.yml).
   On first boot it creates the `admin` and `deploy` users, disables root and password SSH
   login, enables `ufw` and daily security updates (with a 04:00 reboot when needed),
   installs Docker and prepares `/srv/jonastoolbox`.
2. The DNS zone lives at Hetzner (`hcloud zone`); the registrar (OVH) only points the domain
   to Hetzner's nameservers.
3. The files of `deploy/` are copied to `/srv/jonastoolbox` and the `env/*.env` files filled.
4. A deploy key restricted to `ssh-deploy.sh` is created and stored in GitHub's secrets.
5. The teacher creates their own account in each environment (the password is printed once).

The exact commands are in [`deploy/RUNBOOK.md`](https://github.com/Ciran0/jonastoolbox/blob/main/deploy/RUNBOOK.md).

### Working with an AI agent

An agent on the admin PC can use `hcloud`, `ssh admin@…` and `gh` with the teacher's
permission prompts. Rules for it:

- Work and test on **staging** or **dev** (fake data only).
- On **production**, only deploy, read logs and run backups, each command approved by the
  teacher; never read student data or copy the database off the server.
- Passwords (teacher accounts, backup repository) are created by the teacher, never by the
  agent.

## Backups

- **Nightly**: `jt-server backup /backups/jonastoolbox.sqlite` inside the production container
  (SQLite `VACUUM INTO`: a consistent copy while the app runs), then `rustic backup` to
  off-site EU storage, encrypted with a password kept outside the server (password manager).
  Retention: 30 daily, 12 monthly. Script: `deploy/backup.sh`.
- **Before every production deploy**: a local consistent copy,
  `backups/jonastoolbox-pre-deploy.sqlite` (`deploy.sh` runs `backup.sh pre-deploy` as the
  `deploy` user, which has no access to the off-site repository).
- **Status (2026-12-21)**: off-site backups are not set up yet; they must be before real
  student data goes on the site (runbook section 6).
- **Restore test** every term: restore the latest backup into a temporary folder, check the
  file and start the app on it without any network (runbook). Real data never goes to staging.
  A backup that has never been restored is not a backup.

## Monitoring

- Docker restarts the app if it crashes; the deploy job checks `/health`.
- **To do** once production runs: an external uptime check (a free monitoring service, or a
  scheduled GitHub Action calling `/health`) that sends an email if the site is down.
- Logs: `docker compose logs app-prod`, JSON lines, rotated by size (14 files of 10 MB).

## Local development

No Docker needed on the development PC:

```sh
cargo leptos watch        # http://127.0.0.1:3000, hot reload, local SQLite in ./data/dev.sqlite
cargo run -p jt-server -- seed-demo   # fills the dev database with a teacher, classes and fake students
```
