# Runbook

## Start locally

From the repository root, with `.env` filled for the local database and Redis:

```bash
cargo run -p api
cargo run -p worker
```

The API listens on `HOST` and `PORT`, default `0.0.0.0:8080`.

The web app, in another terminal:

```bash
cd web
npm install
npm run dev
```

## Health

`GET /health` returns `{"status":"ok"}`.

`GET /metrics` needs a signed-in session. It returns done, review, failed and held counts, plus average latency and average cost. An agent sees only that agent's calls.

## Stuck jobs

Audits stay `queued` while the worker is down or the model is unavailable. After the worker returns, it reads the stream again. The sweeper republishes audits still queued after five minutes.

## Model outage

A failed model call marks that audit `needs_review`. New uploads still return and stay queued until the worker processes them.

## Key rotation

Change `LLM_API_KEY` in the environment and restart the worker. Do not put the key in the repository.

## Stop

Stop the API and worker processes. Local Postgres and Redis stay in the shared containers.
