# RFC: Call Audit System for Tarango Net

- Status: accepted
- Authors: yousuf-001
- Date: 2026-03-10

## Problem

Tarango Net supervisors only sample a few customer-care calls. The system must accept call transcripts, audit every call against the six-item QA checklist in `docs/qa-policy.md`, store results for analytics, and expose a role-scoped web UI (supervisor sees all calls; agent sees own calls). Unreliable model output must be marked for human review. The system must run locally via Docker Compose and deploy to the provided VM over HTTPS.

## Assumptions

- Solo delivery on branch `yousuf-001`; that branch owns API, worker, web, evals, infra, and ops. Sync to `integration` is managed by yousuf-001.
- English transcripts are in scope for MVP; Bangla/mixed, audio/STT, and audit Q&A are out of scope.
- Model access is via an OpenAI-compatible HTTP API (key and base URL from env). Exact model id is recorded in an ADR and the evaluation report.
- Two seeded users exist for demo: one supervisor, one agent.
- Repeated upload of the same `call_id` returns the existing call and does not enqueue a second audit.

## Design

### Components

- `api/` — Rust (axum): auth, ingest, call list/detail, analytics read, health.
- `worker/` — Rust (tokio): consume RabbitMQ jobs, call model, validate audit JSON schema, write Postgres + ClickHouse.
- `web/` — React + TypeScript: login, call list, call detail with evidence highlighting, dashboard.
- `infra/` — Docker Compose (Postgres, ClickHouse, RabbitMQ, api, worker, nginx), nginx config.
- `evals/` — labelled set (≥30) and a command that reports agreement per checklist item.
- `shared/` — shared Rust types for transcripts and audit results.

### Data flow

1. Client uploads transcript → API upserts by `call_id` in Postgres.
2. On first insert only, API publishes `{ call_id }` to RabbitMQ.
3. Worker loads transcript, prompts model with policy + schema, validates output.
4. Valid result → audit row + ClickHouse facts; invalid/unreliable → `human_review`.
5. Web reads through API; dashboard aggregates from ClickHouse (API may fall back to Postgres counts if CH is empty during early MVP).

### Data model (Postgres)

- `users(id, username, password_hash, role, agent_id)`
- `calls(call_id PK, agent_id, agent_name, started_at, language, transcript jsonb, status, created_at)`
- `audits(call_id PK/FK, result jsonb, model, latency_ms, cost_usd, created_at)`

### API surface

- `POST /auth/login`
- `POST /calls` (single or array)
- `GET /calls`, `GET /calls/:call_id`
- `GET /analytics/summary`
- `GET /health`
- `GET /metrics`

### Auth

JWT bearer tokens. Roles: `supervisor` | `agent`. Agent queries filtered by `agent_id`.

## Failure Handling

| Case | Behaviour |
|---|---|
| Duplicate `call_id` | 200 with existing call; no new queue job |
| Malformed transcript | 400; no job |
| Model timeout / 5xx | Retry with backoff; then leave call `failed` or requeue limited times; metrics incremented |
| Invalid model JSON / schema | One repair attempt; then `human_review` |
| ClickHouse write failure | Audit remains in Postgres; log error; retry path documented in runbook |

## Evaluation Plan

- Build ≥30 labelled calls under `evals/labelled/` (synthetic, policy-driven, including pass/fail/N/A cases). Start from `evals/fixtures/sample-calls.json` patterns.
- Command: `cargo run -p evals` (or script) runs the same scoring path and prints agreement per checklist item vs gold `labels.verdict`.
- README records agreement, model id, and measured cost per call.

## Work Split

| Part | Owner |
|---|---|
| API service | yousuf-001 |
| Audit worker | yousuf-001 |
| Web app | yousuf-001 |
| Analytics and dashboard | yousuf-001 |
| Evaluation set and command | yousuf-001 |
| Deployment and pipeline | yousuf-001 |
| Logs, metrics and runbook | yousuf-001 |

## Capacity (design calculation)

Operating point from the task figures: 9,000 calls/day, 1,100 in the peak hour, median ~1,300 tokens, average 3,000 model tokens per call, 60 requests/minute and 90,000 tokens/minute, 8,000 tokens per request, result within 10 minutes of upload.

- Peak arrival is 1,100 / 60 ≈ **18.4 calls per minute**. That is under the 60 request/minute cap when each call is one model request. A repair pass on a fraction of calls still fits if fewer than about two thirds of calls are repaired (18.4 × 2 = 36.8 requests/minute).
- Token rate at the average budget: 18.4 × 3,000 ≈ **55,000 tokens/minute**, under the 90,000 cap.
- A single request is capped at 8,000 tokens. Calls above that (about 1 in 100, and any call above 9,000 tokens) cannot be sent whole. Those are a human-review case, not a silent pass.
- Latency: 1,100 calls must finish inside a rolling 10 minutes only if service rate stays ahead of arrival. At a 5 second model round trip, one worker completes 12 calls/minute, which is **short of 18.4**. Two in-flight requests cover the peak (24/minute) with queue wait under 10 minutes. This build runs one worker with three short retries; it is not sized to the peak until a second consumer or in-flight limit is added.
- A two-hour model outage: uploads still insert and enqueue. This build retries each job three times in-process, then marks `failed` and does not requeue, so a long outage does **not** yet keep every call waiting without a second audit. Requeue-with-backoff remains a gap.
- One 4 vCPU / 8 GB VM runs Postgres, ClickHouse, RabbitMQ, API, worker, and nginx. The web app is on Cloudflare Pages, off the VM.

Measured cost is in the README evaluation report. A peak-hour load test on the VM has not been run.

## Call score

`docs/qa-policy.md` defines verdicts, not a numeric call score. Assumption used by the API and dashboard: **call score = passes / applicable items**, where `not_applicable` is excluded. If every item is `not_applicable`, the score is null.

## Out of Scope

- Bangla / mixed-language first-class support
- Natural-language question box over audit data
- Audio upload and speech-to-text
- Fancy UI / extra dashboard charts beyond required pass-rate views
