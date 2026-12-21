# 0007 ARM server, set up by cloud-init and driven from the CLI

- Status: Accepted
- Date: 2026-12-21

## Context

ADR 0005 chose a small Hetzner VPS. When the server was ordered, the planned x86 type (CX23,
2 cores / 4 GB, €6.64) was out of stock in every EU location; the remaining x86 types under
€10 had 1-2 GB of RAM, too little for Caddy and three app containers. The project is also
maintained with an AI coding agent on the teacher's PC, which can run command-line tools
but not click through web consoles.

## Decision

- Use the ARM type **CAX11** (2 cores, 4 GB, €7.25) in Falkenstein. Build the container image
  for `linux/arm64` natively on GitHub's free ARM runner (`ubuntu-24.04-arm`), not under
  emulation.
- Describe the server in the repository: `deploy/cloud-init.yml` does the first-boot setup,
  `deploy/hetzner/` holds the firewall rules and the DNS zone.
- Host the DNS zone at Hetzner (the registrar, OVH, only delegates to it) so that servers,
  firewall and DNS are all managed with one CLI, `hcloud`.
- The teacher creates accounts, pays and enters secrets (API token, passwords); the agent
  uses the CLI tools already authorised on the PC, with the teacher approving commands.

## Consequences

- The server can be rebuilt from the repository in minutes (RUNBOOK.md sections 2-4).
- The image only runs on ARM. Moving back to x86 means changing `runs-on` and `platforms`
  in `build-image.yml`; nothing else in the code depends on the architecture.
- The Hetzner API token on the admin PC can create and delete servers: it is revoked in the
  Hetzner console if the PC is lost.
