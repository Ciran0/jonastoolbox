# Server runbook

Exact commands for the VPS described in [docs/src/hosting.md](../docs/src/hosting.md).
Commands run as the `admin` user unless written otherwise. Replace `<…>` placeholders.

## 1. Create the server (once)

1. Hetzner Cloud → new server: Ubuntu 24.04, CX22 (or CAX11 ARM), location Falkenstein or
   Nuremberg, your SSH key, enable *Backups*.
2. DNS at the registrar of `jonastoolbox.be`: `A` (and `AAAA`) records for `@`, `www`,
   `staging` and `dev` → the server's IPs.
3. First login as root, then:

```sh
adduser --disabled-password --gecos "" admin && usermod -aG sudo admin
mkdir -p /home/admin/.ssh && cp ~/.ssh/authorized_keys /home/admin/.ssh/ && chown -R admin: /home/admin/.ssh
passwd admin                      # sudo password, store it in your password manager
sed -i 's/^#\?PermitRootLogin.*/PermitRootLogin no/; s/^#\?PasswordAuthentication.*/PasswordAuthentication no/' /etc/ssh/sshd_config
systemctl restart ssh
apt update && apt install -y ufw unattended-upgrades sqlite3
ufw allow 22 && ufw allow 80 && ufw allow 443 && ufw --force enable
dpkg-reconfigure -f noninteractive unattended-upgrades
```

4. Docker (as admin): follow https://docs.docker.com/engine/install/ubuntu/ (apt repository
   method), then `sudo usermod -aG docker admin`.

## 2. Install JonasToolbox (once)

```sh
sudo mkdir -p /srv/jonastoolbox && sudo chown admin: /srv/jonastoolbox
cd /srv/jonastoolbox
# copy the repository's deploy/ folder here (scp or git clone + cp), then:
mkdir -p data/prod data/staging data/dev backups
sudo chown -R 10001:10001 data backups        # the container's non-root user
for f in env/*.env.example; do cp "$f" "${f%.example}"; done
nano env/caddy.env                             # ACME_EMAIL
chmod 600 env/*.env
docker compose --env-file tags.env up -d      # tags.env may be empty at first: uses :latest
```

The first image only exists after a CI run on `main` (see below). Until then use
`deploy.sh staging <tag>` once an image exists.

Teacher accounts (the password is printed once, store it in your password manager):

```sh
docker compose --env-file tags.env exec app-prod jt-server create-teacher --username jonas --name "Jonas G."
docker compose --env-file tags.env exec app-staging jt-server create-teacher --username jonas --name "Jonas G."
docker compose --env-file tags.env exec app-staging jt-server seed-demo   # fake class for testing
```

## 3. Deploy user for GitHub Actions (once)

```sh
sudo adduser --disabled-password --gecos "" deploy && sudo usermod -aG docker deploy
sudo chown deploy: /srv/jonastoolbox && sudo touch /srv/jonastoolbox/tags.env && sudo chown deploy: /srv/jonastoolbox/tags.env   # deploy.sh writes tags.env (data/ stays owned by 10001)
ssh-keygen -t ed25519 -N "" -f deploy_key -C github-actions
sudo mkdir -p /home/deploy/.ssh
echo "command=\"/srv/jonastoolbox/ssh-deploy.sh\",no-port-forwarding,no-agent-forwarding,no-pty,no-X11-forwarding $(cat deploy_key.pub)" | sudo tee /home/deploy/.ssh/authorized_keys
sudo chown -R deploy: /home/deploy/.ssh && sudo chmod 600 /home/deploy/.ssh/authorized_keys
ssh-keyscan <server-ip>                        # → DEPLOY_KNOWN_HOSTS
cat deploy_key                                 # → DEPLOY_SSH_KEY, then: shred -u deploy_key
```

GitHub → repository → Settings → Environments: create `dev`, `staging`, `production`
(optionally *required reviewers* on production) and add `DEPLOY_SSH_KEY`, `DEPLOY_HOST`,
`DEPLOY_KNOWN_HOSTS` as repository secrets.

The container images are public on GHCR (the repository is public), so the server needs no
registry login. If the package is private: `docker login ghcr.io` with a read-only token.

## 4. Backups (once)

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

4. Run `sudo /srv/jonastoolbox/backup.sh manual` once and check `rustic snapshots`.

## Routine operations

| Task | Command (in `/srv/jonastoolbox`) |
|---|---|
| Deploy by hand | `./deploy.sh staging main-<sha>` |
| Roll back production | `./deploy.sh production v<previous>` |
| Logs | `docker compose --env-file tags.env logs -f --tail 100 app-prod` |
| What runs where | `cat tags.env` |
| Reset dev | `docker compose --env-file tags.env stop app-dev && rm data/dev/* && docker compose --env-file tags.env up -d app-dev` |

## Restore test (every term)

```sh
sudo rustic restore latest:backups/jonastoolbox.sqlite /tmp/restore/
docker compose --env-file tags.env stop app-staging
cp /tmp/restore/jonastoolbox.sqlite data/staging/jonastoolbox.sqlite && rm -f data/staging/*-wal data/staging/*-shm
sudo chown 10001:10001 data/staging/jonastoolbox.sqlite
docker compose --env-file tags.env up -d app-staging   # log in on staging, check a class
# afterwards: wipe staging again (it must not keep real student data)
docker compose --env-file tags.env stop app-staging && rm -f data/staging/* /tmp/restore -r && docker compose --env-file tags.env up -d app-staging
```

## Restore production (disaster)

Same as the restore test, into `data/prod/` with `app-prod` stopped. If the server itself is
lost: new server (sections 1–3), then restore.
