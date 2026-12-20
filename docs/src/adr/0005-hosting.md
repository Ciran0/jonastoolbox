# 0005 EU VPS with Docker Compose and Caddy

- Status: Accepted
- Date: 2026-12-20

## Context

The app stores minors' data (GDPR), must be cheap, and is operated by one person. It is a single
binary with a SQLite file that needs persistent storage.

## Decision

Host on a small **Hetzner Cloud** VPS in the EU, running **Docker Compose** with **Caddy** as
reverse proxy (automatic HTTPS), a production and a staging container, nightly encrypted
backups with **rustic** to EU storage. Images are built by GitHub Actions and pulled from
GitHub Container Registry.

Rejected: US-based PaaS (data transfer questions for minors' data), Rust-specific PaaS
offerings (small providers whose offers have changed over time), Kubernetes (far too much for
one app).

## Consequences

- ≈ €7-10/month, predictable; full control; portable to any Docker host (Scaleway, OVH, school
  server).
- Server maintenance is ours: security updates are automated, a runbook documents the rest.
- A single server is a single point of failure; acceptable for a classroom tool, mitigated by
  snapshots, off-site backups and a tested restore procedure.
