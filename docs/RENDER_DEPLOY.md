# Deploying to Render

Interim only. A free always-on VM was not available for this submission, so the stack is on Render for the demo. This is not how production should look (BRIEF: one Linux VM + nginx, private worker on that host, frontend on Pages). Do not copy this hosting shape into prod.

The worker is a free web service (Render has no free private worker). Demo only: in real life / production the worker has no public-facing API and no public URL; it runs private on the VM. The Render URL exists only for free-tier health checks.

The repository includes a Render Blueprint, [`render.yaml`](../render.yaml). It creates the following, with the database, Redis, API and worker in the **Singapore** region (Render's default would be Oregon, and a region can't be changed after creation):

| Resource             | Type                    | Notes                                                                 |
|----------------------|-------------------------|-----------------------------------------------------------------------|
| `database`           | PostgreSQL (free)       | Render creates PostgreSQL 18 by default. Free databases expire after 30 days |
| `redis`              | Key Value (free)        | Internal only (`ipAllowList: []`), `noeviction`                       |
| `call-audit-api`     | Web service, Docker     | Migrates and seeds login users on boot, then serves the API           |
| `call-audit-worker`  | Web service, Docker (free) | Demo only. Prod worker has no public API/URL. Here: health URL only for free tier |
| `call-audit-web`     | Static site             | SPA rewrite, long cache on hashed assets                              |

## Steps

1. Push the repository to GitHub (private copy of the template; do not push secrets).
2. In Render, go to **Blueprints → New Blueprint Instance** and select the repository.
3. When prompted:
   - **`WEB_ORIGIN`:** the frontend URL, e.g. `https://call-audit-web.onrender.com`. You can fill it in after the first deploy (CORS will fail until it matches).
   - **`LLM_API_KEY`:** OpenRouter (or other) key for the worker.
4. Apply. Render provisions the database and Redis, then builds and deploys the services. `AUTH_SUPERVISOR_PASSWORD` and `AUTH_AGENT_PASSWORD` are generated automatically.
5. Demo logins (set on the API service env; not committed): `supervisor` / `supervisor-local`, `agent` / `agent-local`. Boot updates password hashes from env, so changing those values and redeploying updates login. Share reviewer logins privately, not in the repo.
6. Set `WEB_ORIGIN` on the API to the static site URL if you skipped it, then redeploy the API.
7. Open the frontend URL and sign in as `supervisor` or `agent`.

Check the deployment:

- `GET https://<api>/health` should return `{"status":"ok"}`.
- Upload a sample call and confirm the worker moves it out of `queued`.

## Notes

- **Cold starts:** free API and free worker both sleep after about 15 minutes idle. After sleep, wake them before expecting queue jobs to finish.
- **Migrations and users on boot** run inside the API process (`sqlx` migrate + `ensure_users`). Safe to restart; migrations are idempotent.
- **Frontend API URL:** the frontend reads the backend URL at build time (`VITE_API_BASE_URL`, taken from the API's `RENDER_EXTERNAL_URL`).
  - If the frontend ends up calling the wrong address, set `VITE_API_BASE_URL` on `call-audit-web` by hand to the API URL.
  - After that, or whenever the API URL changes, redeploy the frontend with **Clear build cache & deploy**.
- **BRIEF vs this path:** the client brief prefers one Linux VM + nginx and Cloudflare Pages. This blueprint is interim demo hosting only; prod should not stay on Render.

## Other platforms

The same images run anywhere containers run:

```bash
docker build -f infra/api.Dockerfile -t call-audit-api .
docker build -f infra/worker.Dockerfile -t call-audit-worker .

docker run -d -p 8080:8080 \
  -e DATABASE_URL=... -e REDIS_URL=... \
  -e AUTH_SUPERVISOR_PASSWORD=... -e AUTH_AGENT_PASSWORD=... \
  -e WEB_ORIGIN=... \
  call-audit-api

docker run -d \
  -e DATABASE_URL=... -e REDIS_URL=... \
  -e LLM_API_KEY=... \
  call-audit-worker
```

## Pre-deploy verification

The blueprint should be checked before any real deploy:

- **Schema:** `render.yaml` validates against Render's published JSON Schema (`render.com/schema/render.yaml.json`).
- **Docker builds:** `docker build -f infra/api.Dockerfile .` and `docker build -f infra/worker.Dockerfile .` succeed locally.
- **Frontend:** `cd web && npm ci && npm run build` with `VITE_API_BASE_URL` set to a placeholder API URL.
