# Server runbook

Operations guide for the JonasToolbox server described in
[docs/src/hosting.md](../docs/src/hosting.md). Everything here is done from the admin PC with
the Hetzner CLI (`hcloud`), `ssh` and `gh`, so it can be followed by a person or by an AI
agent working on that PC.

## Current infrastructure

Last updated: 2027-01-01.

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

1. First production release (tag `v0.1.0`) and the teacher account there (section 5).
2. **Off-site backups (section 6) before any real student data.** Hetzner server backups
   (+20 %) are off until then.
3. External uptime check (hosting.md › Monitoring).

Staging and dev are deployed and healthy. The hardened settings of 2026-12-23 were applied on
2027-01-01; the files they replaced are in `/root/before-hardening-2027-01-01`.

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

### Hardening an existing server

`cloud-init.yml` only runs on a new server. To bring an older one to the same state, copy the
files as above, then (staging and dev restart, a few seconds):

```sh
sudo chmod 700 /srv/jonastoolbox/data /srv/jonastoolbox/backups
printf '\nX11Forwarding no\nMaxAuthTries 3\n' | sudo tee -a /etc/ssh/sshd_config.d/10-jonastoolbox.conf
sudo sshd -t && sudo systemctl reload ssh      # keep this session open until a new one works
cd /srv/jonastoolbox
sudo -u deploy docker compose --env-file tags.env up -d caddy app-staging app-dev
curl -fsS https://staging.jonastoolbox.be/health
```

Name the services: a bare `up -d` would also start `app-prod`. Before the first release there
is no production image to run.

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

Commands run on the server as `admin`; `uXXXXX` is the user name of the Storage Box. Steps 1
to 5 can be done before production is deployed, step 6 only after.

1. In the Hetzner Console, create a Storage Box (BX11, in Germany or Finland) with a
   password of its own. In its settings, enable *SSH support* and *External reachability*.
2. Create a key for it and install it (asks for the password of the box once). The first
   connection also stores the identity of the box, which rustic needs:

   ```sh
   sudo ssh-keygen -t ed25519 -N '' -f /root/.ssh/storagebox
   sudo cat /root/.ssh/storagebox.pub | sudo ssh -p 23 uXXXXX@uXXXXX.your-storagebox.de install-ssh-key
   ```

3. Install rustic (the server is ARM64; see https://github.com/rustic-rs/rustic/releases for
   the current version):

   ```sh
   cd "$(mktemp -d)"
   F=rustic-v0.12.1-aarch64-unknown-linux-musl.tar.gz
   curl -fLO "https://github.com/rustic-rs/rustic/releases/download/v0.12.1/$F"
   curl -fLO "https://github.com/rustic-rs/rustic/releases/download/v0.12.1/$F.sha256"
   sha256sum "$F"; cat "$F.sha256"   # the two sums must be the same
   tar xzf "$F" && sudo install -m 755 rustic /usr/local/bin/rustic && rustic --version
   ```

4. Write the configuration (`sudo install -d -m 700 /root/.config/rustic`, then
   `sudo nano /root/.config/rustic/rustic.toml`, then `sudo chmod 600` on the file). **Keep the
   repository password in the password manager: without it the backups cannot be read.**

   ```toml
   [repository]
   repository = "opendal:sftp"
   password = "<long random password>"

   [repository.options]
   endpoint = "ssh://uXXXXX.your-storagebox.de:23"
   user = "uXXXXX"
   key = "/root/.ssh/storagebox"
   root = "/home/jonastoolbox" # a Storage Box only accepts files under /home
   ```

5. Create the repository, send a harmless file, and plan the nightly run:

   ```sh
   sudo rustic init
   sudo rustic backup --tag test /etc/hostname
   sudo rustic snapshots
   sudo crontab -e
   ```

   ```cron
   PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
   30 2 * * * /srv/jonastoolbox/backup.sh nightly >> /var/log/jonastoolbox-backup.log 2>&1
   ```

6. Once production runs: `sudo /srv/jonastoolbox/backup.sh manual`, `sudo rustic snapshots`,
   then the restore test below.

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

### Once a month: update Caddy

Ubuntu updates itself and every release brings a fresh app, but nothing updates Caddy, the
program that faces the internet. The sites are down for a few seconds:

```sh
cd /srv/jonastoolbox
sudo docker compose --env-file tags.env pull caddy
sudo docker compose --env-file tags.env up -d caddy
curl -fsS https://staging.jonastoolbox.be/health
```

## Restore test (every term)

Checks the latest off-site backup without copying real data to staging. Only counts are shown.

```sh
sudo rustic restore latest:backups/jonastoolbox.sqlite /root/restore-test/
sudo sqlite3 /root/restore-test/jonastoolbox.sqlite 'PRAGMA integrity_check; SELECT count(*) FROM users; SELECT count(*) FROM activity_records;'
# The app starts on it (no network, removed afterwards):
sudo chown -R 10001:10001 /root/restore-test
. /srv/jonastoolbox/tags.env
docker run -d --rm --name restore-test --network none -e JT_ENV=production -e JT_PUBLIC_URL=https://jonastoolbox.be \
  -v /root/restore-test:/data ghcr.io/ciran0/jonastoolbox:$PROD_TAG
sleep 3; docker exec restore-test curl -fsS http://127.0.0.1:3000/health; docker stop restore-test
sudo rm -r /root/restore-test
```

## Restore production (disaster)

Stop `app-prod`, restore as in the test but into `data/prod/`, delete the old `-wal` and `-shm`
files there, `chown 10001:10001` the database, start `app-prod`. After a bad release,
`backups/jonastoolbox-pre-deploy.sqlite` is the most recent copy. If the server itself is
lost: rebuild it (sections 2-4), then restore.
