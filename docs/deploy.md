# Deployment

How to run Call Audit on **localhost** and on the **live testing server**. Branch owner: `yousuf-001`.

**Do not put real hostnames, IPs, SSH keys, API keys, or passwords in this repository.** Keep those in the team channel, your password manager, and GitHub Actions secrets/vars only.

Related: [README](../README.md), [runbook](runbook.md), [`.github/workflows/deploy.yml`](../.github/workflows/deploy.yml).

---

## Choose a path

| Path | When to use | Web | API |
|---|---|---|---|
| [A. Localhost](#a-localhost) | Day-to-day build, demos on your machine | Vite (`npm run dev`) | Compose nginx → `http://localhost:8080` |
| [B. Live testing server](#b-live-testing-server) | Shared deploy for freeze / graders | Cloudflare Pages | Compose on VM behind Cloudflare HTTPS |

Both paths use the same Compose stack (`infra/docker-compose.yml`): `postgres`, `clickhouse`, `rabbitmq`, `api`, `worker`, `nginx`.

---

## Shared: environment file

On every machine that runs Compose (laptop or VM):

```bash
cp .env.example .env
chmod 600 .env
# edit .env — never commit it
```

| Variable | Localhost | Live testing |
|---|---|---|
| `DATABASE_URL` / `AMQP_URL` / `CLICKHOUSE_URL` | Host ports from `.env.example` if you run binaries on the host; **Compose overrides** these to Docker service names for `api`/`worker` containers | Same — leave Compose overrides alone |
| `JWT_SECRET` | Fine to keep a local-only value | Long random string; changing it invalidates sessions |
| `MODEL_API_KEY` | Required for real audits | Same key (or capped key from hiring contact) |
| `MODEL_BASE_URL` / `MODEL_NAME` | Per ADR | Same unless you deliberately change |
| `SEED_SUPERVISOR_*` / `SEED_AGENT_*` | Defaults in `.env.example` OK for local | Stronger passwords for the shared demo |
| `SEED_AGENT_ID` | e.g. `A-01` — must match uploaded calls for agent role | Same rule |
| `VITE_API_BASE_URL` | `http://localhost:8080` for Vite | `https://<API_HOSTNAME>` at Pages / Actions build time |

`VITE_*` is baked into the web build. It is **not** read by the Rust API/worker containers.

---

## A. Localhost

### A.1 Prerequisites

- Docker Engine + Compose plugin
- Node 22+ (for the web app)
- Optional: Rust toolchain for `cargo test` / `cargo run -p evals` / running API outside Compose

```bash
docker version
docker compose version
node -v
```

### A.2 Shape

```text
Browser
  │
  ├─ http://localhost:5173     → Vite (web/)
  │
  └─ http://localhost:8080     → nginx (Compose)
                                    → api :3000
                                         ├─ postgres :5433→5432
                                         ├─ rabbitmq :5672 → worker
                                         └─ clickhouse :8123
```

### A.3 Bring up backend (Compose)

From the repo root:

```bash
cp .env.example .env          # set MODEL_API_KEY at minimum
docker compose -f infra/docker-compose.yml up --build
```

Detached:

```bash
docker compose -f infra/docker-compose.yml up --build -d
docker compose -f infra/docker-compose.yml ps
curl -sS http://localhost:8080/health
```

Expect healthy `api`, `worker`, `postgres`, `rabbitmq`, `clickhouse`, `nginx`. `/health` → HTTP 200.

Logs:

```bash
docker compose -f infra/docker-compose.yml logs -f api worker
```

Stop:

```bash
docker compose -f infra/docker-compose.yml down
```

### A.4 Web (Vite)

```bash
cd web
npm install
# ensure root .env (or shell) has:
# VITE_API_BASE_URL=http://localhost:8080
npm run dev
```

Open the URL Vite prints (usually `http://localhost:5173`). Log in with seeded users from `.env.example` (`supervisor` / `agent` locally).

### A.5 Optional: API/worker on the host

If you prefer `cargo run` while deps stay in Compose, start only infra services and point `.env` at published ports (as in `.env.example`: Postgres `5433`, RabbitMQ `5672`, ClickHouse `8123`):

```bash
docker compose -f infra/docker-compose.yml up -d postgres rabbitmq clickhouse
cargo run -p api
cargo run -p worker   # second terminal
```

### A.6 Local checks

```bash
cargo test
cargo run -p evals
```

Manual:

1. `GET http://localhost:8080/health` → 200
2. Login supervisor + agent in the web app
3. Upload a call from `evals/fixtures/sample-calls.json` once
4. Upload the same `call_id` again → no second audit job
5. Agent sees only own `agent_id`; supervisor sees all

### A.7 Localhost checklist

- [ ] `.env` created; `MODEL_API_KEY` set; not committed
- [ ] Compose up; `/health` OK on `:8080`
- [ ] Vite running with `VITE_API_BASE_URL=http://localhost:8080`
- [ ] Login, upload, idempotency, role scoping verified
- [ ] `cargo test` (and evals when audit logic changes)

---

## B. Live testing server

### B.1 Target shape

```text
Browser
  │
  ├─ https://<WEB_HOSTNAME>     → Cloudflare Pages (React build from web/)
  │
  └─ https://<API_HOSTNAME>     → Cloudflare proxy (HTTPS)
                                    → origin nginx on the VM
                                         → api :3000
                                              ├─ postgres
                                              ├─ rabbitmq → worker
                                              └─ clickhouse
```

| Piece | Where it runs |
|---|---|
| API, worker, Postgres, RabbitMQ, ClickHouse, nginx | One Linux VM via Docker Compose |
| Web UI | Cloudflare Pages |
| TLS | Cloudflare (orange-cloud). Origin can stay HTTP. |
| Deploy automation | GitHub Actions → SSH/Compose on the VM + Pages publish |

Compose maps nginx as **`8080:80`** by default. On the live VM, either change to `"80:80"` or forward host `:80` → `127.0.0.1:8080` so Cloudflare can reach the origin. Match whatever ports the hiring contact already opened.

### B.2 Access you receive privately (not in git)

1. SSH to the Linux VM
2. Two hostnames (API + web), or the layout that was issued
3. Cloudflare / Pages project access
4. Model API key (spending-capped)
5. Permission to set GitHub Actions secrets and variables

Ask in the team channel if any of these are missing.

### B.3 Prerequisites on the VM

```bash
# Example for Debian/Ubuntu — adapt to the image you were given
sudo apt-get update
sudo apt-get install -y ca-certificates curl git
curl -fsSL https://get.docker.com | sudo sh
sudo usermod -aG docker "$USER"
# log out and back in so docker group applies
docker version
docker compose version
```

Clone and switch to the deploy branch (`yousuf-001` until synced to `integration`):

```bash
git clone https://github.com/johnefemer/call-audit-build-sprint.git
cd call-audit-build-sprint
git switch yousuf-001
```

Prefer something like `/opt/call-audit` and a non-root user in the `docker` group.

### B.4 Environment on the VM

```bash
cp .env.example .env
chmod 600 .env
# set JWT_SECRET, MODEL_API_KEY, stronger seed passwords — never commit
```

Compose overrides `DATABASE_URL`, `AMQP_URL`, and `CLICKHOUSE_URL` to Docker DNS names. Do not point containers at `localhost` for sibling services.

Optional hardening:

- Change default DB/queue passwords in Compose + recreate volumes
- Do not publish Postgres/RabbitMQ/ClickHouse on the public interface (drop host `ports:` or bind `127.0.0.1`)

### B.5 First bring-up on the VM

```bash
docker compose -f infra/docker-compose.yml up --build -d
docker compose -f infra/docker-compose.yml ps
curl -sS http://127.0.0.1:8080/health
```

Update after a push:

```bash
cd /path/to/call-audit-build-sprint
git pull
docker compose -f infra/docker-compose.yml up --build -d
```

Logs:

```bash
docker compose -f infra/docker-compose.yml logs -f api worker nginx
```

### B.6 Cloudflare: API hostname → VM

1. DNS **A**/**AAAA** for `<API_HOSTNAME>` → VM public IP
2. Proxied (orange cloud) so TLS terminates at Cloudflare
3. SSL mode: **Flexible** for HTTP origin; **Full** if the VM also has TLS
4. Firewall allows Cloudflare → nginx port (80 or 8080)

```bash
curl -sS https://<API_HOSTNAME>/health
```

### B.7 Cloudflare Pages: web app

Verify build:

```bash
cd web
npm ci
VITE_API_BASE_URL=https://<API_HOSTNAME> npm run build
```

**A. Dashboard / Git integration**

1. Open the provided Pages project
2. Connect this repo (or upload `web/dist`)
3. Root `web`, build `npm ci && npm run build`, output `dist`
4. Env: `VITE_API_BASE_URL=https://<API_HOSTNAME>`
5. Attach `<WEB_HOSTNAME>` as custom domain

**B. Wrangler from CI** (once secrets exist)

Wire the wrangler step in `.github/workflows/deploy.yml`:

| Name | Where | Purpose |
|---|---|---|
| `VITE_API_BASE_URL` | Actions **variable** | Public API URL in the SPA |
| `CLOUDFLARE_API_TOKEN` | Actions **secret** | Pages deploy |
| `CLOUDFLARE_ACCOUNT_ID` | Actions **secret** | Account id |

```bash
npx wrangler pages deploy web/dist --project-name=<PAGES_PROJECT>
```

Open `https://<WEB_HOSTNAME>`, confirm Network calls go to `https://<API_HOSTNAME>`. CORS is permissive for the sprint; tighten later to the Pages origin if needed.

### B.8 GitHub Actions

Workflow already:

- Builds web with `vars.VITE_API_BASE_URL`
- Builds API/worker images on push to `yousuf-001` / `integration` and `workflow_dispatch`

Still stubbed until access exists:

1. Pages publish (wrangler + Cloudflare secrets)
2. VM deploy over SSH (`VM_HOST`, `VM_USER`, `VM_SSH_KEY`) → `git pull` + `compose up --build -d`, or registry pull

| Kind | Name | Used for |
|---|---|---|
| Variable | `VITE_API_BASE_URL` | Web build |
| Secret | `MODEL_API_KEY` | Optional remote `.env` injection — never echo |
| Secret | `VM_SSH_KEY` / `VM_HOST` / `VM_USER` | Compose deploy |
| Secret | `CLOUDFLARE_API_TOKEN` / `CLOUDFLARE_ACCOUNT_ID` | Pages |
| Secret | `JWT_SECRET` | Only if CI writes remote `.env` |

Prefer a durable `.env` on the VM that CI does not blindly overwrite.

### B.9 Live verification

1. `GET https://<API_HOSTNAME>/health` → 200
2. Login supervisor + agent (credentials only in team channel / private `.env`)
3. Upload sample call → audited or `human_review`
4. Re-upload same `call_id` → no second job
5. Role scoping + dashboard after a few audits
6. Worker logs clean of repeated model/CH errors

Ops after go-live: [runbook](runbook.md).

### B.10 Rollback (live)

- **Compose:** previous git SHA or image tags, then `compose up --build -d`
- **Pages:** previous deployment → Rollback
- **Bad secret:** rotate with hiring contact; update VM `.env` / Actions; restart `api`/`worker`

### B.11 Freeze handoff (channel only)

Per [SUBMISSION.md](SUBMISSION.md): live web URL + two test logins. Never commit them.

### B.12 Live checklist

- [ ] VM Docker + Compose; repo on deploy branch
- [ ] VM `.env` filled (`JWT_SECRET`, model key, seed users); mode `600`
- [ ] Compose up; local `/health` OK on the VM
- [ ] Cloudflare DNS + proxy; public HTTPS `/health` OK
- [ ] Pages build with `VITE_API_BASE_URL=https://<API_HOSTNAME>`
- [ ] Web domain: login, upload, idempotency, roles OK
- [ ] Actions secrets/vars set (or manual deploy documented)
- [ ] Live URL + logins only in team channel
- [ ] No secrets, IPs, or hostnames in git

---

## Local vs live quick map

| Concern | Localhost | Live testing |
|---|---|---|
| Compose | Laptop: `docker compose -f infra/docker-compose.yml up --build` | Same command on the VM |
| API URL | `http://localhost:8080` | `https://<API_HOSTNAME>` |
| Web | `cd web && npm run dev` | Cloudflare Pages |
| Secrets | Root `.env` (gitignored) | VM `.env` + Actions secrets |
| TLS | None | Cloudflare proxy |
| Seed passwords | `.env.example` defaults OK | Stronger passwords for shared demo |
