# Server runbook

Operations guide for the JonasToolbox server described in
[docs/src/hosting.md](../docs/src/hosting.md). Everything here is done from the admin PC with
the Hetzner CLI (`hcloud`), `ssh` and `gh`, so it can be followed by a person or by an AI
agent working on that PC.

## Current infrastructure

Last updated: 2026-12-21.

| Item | Value |
|---|---|
| Cloud provider | Hetzner Cloud, project `jonastoolbox` |
| Server | `jonastoolbox`, type **CAX11** (2 ARM cores, 4 GB RAM, 40 GB disk), Falkenstein (`fsn1`), Ubuntu 24.04 |
| Addresses | IPv4 `138.199.130.174`, IPv6 `2a01:4f8:c01e:2a69::1` |
| First-boot setup | [`deploy/cloud-init.yml`](cloud-init.yml) |
| Cloud firewall | `jonastoolbox`: TCP 22, 80, 443, UDP 443, ICMP ([`hetzner/firewall-rules.json`](hetzner/firewall-rules.json)) |
| DNS | Zone `jonastoolbox.be` at Hetzner ([`hetzner/jonastoolbox.be.zone`](hetzner/jonastoolbox.be.zone)): `@`, `www`, `staging`, `dev` → server; CAA Let's Encrypt only; SPF/DMARC "never sends mail" |
| Domain registrar | OVH; nameservers set to `hydrogen.ns.hetzner.com`, `oxygen.ns.hetzner.com`, `helium.ns.hetzner.de` |
| Server users | `admin` (SSH key of the admin PC, passwordless sudo), `deploy` (GitHub Actions, forced command) |
| App directory | `/srv/jonastoolbox` (layout in hosting.md) |
| Container images | `ghcr.io/ciran0/jonastoolbox`, **linux/arm64**, built on GitHub's ARM runner |
| GitHub | Environments `dev`, `staging`, `production`; repository secrets `DEPLOY_SSH_KEY`, `DEPLOY_HOST`, `DEPLOY_KNOWN_HOSTS`; ruleset *protect main* (PR + 5 green checks) |
| Cost | Server €7.25 + IPv4 ≈ €0.60 per month (VAT incl.); DNS and firewall free |

Not done yet (in this order):

1. First ARM image and staging deployment (merge of the server-setup PR).
2. Teacher accounts on staging and production (section 5).
3. First production release (tag `v0.1.0`).
4. **Off-site backups (section 6) before any real student data.** Hetzner server backups
   (+20 %) are off until then.
5. External uptime check (hosting.md › Monitoring).

## 1. The admin PC (once)

- **Hetzner CLI**: `winget install HetznerCloud.CLI`, then `hcloud context create jonastoolbox`
  and paste a Read & Write API token from the Hetzner console (Security → API tokens). The
  token is stored in `%APPDATA%\hcloud\cli.toml`; revoke it in the console if the PC is lost.
- **SSH key** with a passphrase, loaded in the Windows ssh-agent:

  ```powershell
  # PowerShell as administrator, once:
  Get-Service ssh-agent | Set-Service -StartupType Automatic; Start-Service ssh-agent
  # normal PowerShell:
  ssh-keygen -t ed25519 -C "jonastoolbox-admin"
  ssh-add $env:USERPROFILE\.ssh\id_ed25519
  ```

- **Connecting**: `ssh admin@138.199.130.174` (or `admin@jonastoolbox.be`). Use Windows'
  OpenSSH (`C:\Windows\System32\OpenSSH\ssh.exe`, the default in PowerShell): it talks to
  the Windows agent. Git Bash's `ssh` does not see that agent.
- **GitHub CLI**: `gh auth login`, for secrets and workflow runs.

## 2. Create or rebuild the server

The server is disposable: everything on it comes from this repository, except the
databases (restore them from backups, section 6) and `env/caddy.env`.

```powershell
cd deploy
hcloud ssh-key create --name jonastoolbox-admin --public-key-from-file $env:USERPROFILE\.ssh\id_ed25519.pub
hcloud firewall create --name jonastoolbox --rules-file hetzner\firewall-rules.json

# cloud-init.yml with the admin key filled in (the repository copy stays generic)
$key = (Get-Content $env:USERPROFILE\.ssh\id_ed25519.pub -Raw).Trim()
(Get-Content cloud-init.yml -Raw).Replace('__ADMIN_SSH_KEY__', $key) | Out-File -Encoding ascii $env:TEMP\cloud-init.yml

hcloud server create --name jonastoolbox --type cax11 --location fsn1 --image ubuntu-24.04 `
  --ssh-key jonastoolbox-admin --firewall jonastoolbox --user-data-from-file $env:TEMP\cloud-init.yml `
  --label app=jonastoolbox
```

If a type is out of stock, list what can be ordered:
`hcloud server-type describe <type> -o json` shows `available` per location. An x86 server
works too, but then `build-image.yml` must build `linux/amd64` again.

Trust the new host key and check the first boot (takes 3-5 minutes):

```sh
ssh-keyscan -t ed25519 <ip>          # Git Bash; append the line to ~/.ssh/known_hosts
ssh admin@<ip> "cloud-init status --wait; docker --version; sudo ufw status"
```

DNS (first time: create the zone; after a rebuild: change the addresses):

```sh
hcloud zone create --name jonastoolbox.be --zonefile hetzner/jonastoolbox.be.zone
hcloud zone rrset set-records jonastoolbox.be @ A --record <new-ipv4>   # same for www, staging, dev and AAAA
hcloud zone describe jonastoolbox.be       # "Delegation status" shows whether OVH points here
```

## 3. Install the app files

From `deploy/` on the admin PC:

```sh
scp docker-compose.yml Caddyfile deploy.sh ssh-deploy.sh backup.sh RUNBOOK.md admin@<ip>:/tmp/
scp env/*.env.example admin@<ip>:/tmp/
ssh admin@<ip>
```

On the server:

```sh
cd /tmp
sudo install -o root -g root -m 644 docker-compose.yml Caddyfile RUNBOOK.md /srv/jonastoolbox/
sudo install -o root -g root -m 755 deploy.sh ssh-deploy.sh backup.sh /srv/jonastoolbox/
for e in prod staging dev; do sudo install -o root -g docker -m 640 $e.env.example /srv/jonastoolbox/env/$e.env; done
sudo install -o root -g docker -m 640 caddy.env.example /srv/jonastoolbox/env/caddy.env
sudo nano /srv/jonastoolbox/env/caddy.env      # ACME_EMAIL = the teacher's address
rm /tmp/*.env.example /tmp/*.sh /tmp/Caddyfile /tmp/docker-compose.yml /tmp/RUNBOOK.md
cd /srv/jonastoolbox && sudo -u deploy docker compose --env-file tags.env up -d caddy
```

The scripts and settings are owned by root, so the `deploy` user can run them but not change
them. `env/` is readable by the `docker` group because Docker Compose reads it as the user
who runs it. Re-copy the files the same way when they change in the repository.

## 4. Deploy key and GitHub secrets (once per server)

On the admin PC (Git Bash), in a temporary folder:

```sh
ssh-keygen -q -t ed25519 -N "" -f deploy_key -C github-actions-deploy
printf 'command="/srv/jonastoolbox/ssh-deploy.sh",no-port-forwarding,no-agent-forwarding,no-pty,no-X11-forwarding %s\n' "$(cat deploy_key.pub)" > authorized_keys
scp authorized_keys admin@<ip>:/tmp/
ssh admin@<ip> "sudo install -d -o deploy -g deploy -m 700 /home/deploy/.ssh && sudo install -o deploy -g deploy -m 600 /tmp/authorized_keys /home/deploy/.ssh/ && rm /tmp/authorized_keys"

gh secret set DEPLOY_SSH_KEY < deploy_key
ssh-keyscan -t ed25519 <ip> | gh secret set DEPLOY_KNOWN_HOSTS
printf '<ip>' | gh secret set DEPLOY_HOST
for e in dev staging production; do gh api -X PUT repos/Ciran0/jonastoolbox/environments/$e; done
shred -u deploy_key; rm deploy_key.pub authorized_keys
```

The private key then exists only in GitHub's secrets. Check the restriction: any command
other than `deploy <environment> <tag>` must answer `usage: deploy <environment> <tag>`.

Optional: GitHub → Settings → Environments → `production` → *Required reviewers*: GitHub then
waits for an approval click before each production deploy.

## 5. Teacher accounts (the teacher does this)

The password is printed once: store it in a password manager. On the server:

```sh
cd /srv/jonastoolbox
docker compose --env-file tags.env exec app-staging jt-server create-teacher --username jonas --name "Jonas G."
docker compose --env-file tags.env exec app-staging jt-server seed-demo   # fake class for testing
docker compose --env-file tags.env exec app-prod jt-server create-teacher --username jonas --name "Jonas G."
```

`app-prod` only exists after the first release (tag `v*`).

## 6. Off-site backups (before real student data)

1. Create a Hetzner Storage Box (EU) and an SSH key for it.
2. Install rustic (https://rustic.cli.rs/docs/installation.html) and write
   `/root/.config/rustic/rustic.toml`:

   ```toml
   [repository]
   repository = "opendal:sftp"
   password = "<long random password — also stored in your password manager>"
   [repository.options]
   endpoint = "ssh://<user>@<user>.your-storagebox.de:23"
   user = "<user>"
   key = "/root/.ssh/storagebox"
   root = "/jonastoolbox"
   ```

3. `sudo rustic init`, then a cron entry (`sudo crontab -e`):

   ```cron
   30 2 * * * /srv/jonastoolbox/backup.sh nightly >> /var/log/jonastoolbox-backup.log 2>&1
   ```

4. Run `sudo /srv/jonastoolbox/backup.sh manual` once and check `sudo rustic snapshots`.

Before each production deploy, `deploy.sh` (as `deploy`) runs `backup.sh pre-deploy`, which
keeps a local copy in `backups/jonastoolbox-pre-deploy.sqlite`. Only the nightly run (as
root) uploads off-site.

## Routine operations

| Task | Command (in `/srv/jonastoolbox`) |
|---|---|
| Deploy by hand | `sudo -u deploy ./deploy.sh staging main-<sha>` |
| Roll back production | `sudo -u deploy ./deploy.sh production v<previous>` |
| Logs | `docker compose --env-file tags.env logs -f --tail 100 app-prod` |
| What runs where | `cat tags.env` |
| Reset dev | `docker compose --env-file tags.env stop app-dev && sudo rm data/dev/* && docker compose --env-file tags.env up -d app-dev` |
| Server state | `hcloud server describe jonastoolbox` (admin PC) |

## Restore test (every term)

```sh
sudo rustic restore latest:backups/jonastoolbox.sqlite /tmp/restore/
docker compose --env-file tags.env stop app-staging
sudo cp /tmp/restore/jonastoolbox.sqlite data/staging/jonastoolbox.sqlite && sudo rm -f data/staging/*-wal data/staging/*-shm
sudo chown 10001:10001 data/staging/jonastoolbox.sqlite
docker compose --env-file tags.env up -d app-staging   # log in on staging, check a class
# afterwards: wipe staging again (it must not keep real student data)
docker compose --env-file tags.env stop app-staging && sudo rm -rf data/staging/* /tmp/restore && docker compose --env-file tags.env up -d app-staging
```

## Restore production (disaster)

Same as the restore test, into `data/prod/` with `app-prod` stopped. After a bad release,
`backups/jonastoolbox-pre-deploy.sqlite` is the most recent copy. If the server itself is
lost: rebuild it (sections 2-4), then restore.
