# RFC: Call Audit System for Tarango Net

- Status: accepted
- Authors: yousuf-001
- Date: 2026-03-10
- Revised: 2026-12-14 (policy version, outage wait, untrusted transcripts, closed data-store ports). Decisions: ADRs 0005–0008. Those four are in the code. CTO summary: [docs/adrs/0000-overall-call-audit.md](../adrs/0000-overall-call-audit.md) (register of ADR 0001–0008).

## Problem

Tarango Net supervisors only sample a few customer-care calls. The system must accept call transcripts, audit every call against the six-item QA checklist in `docs/qa-policy.md`, store results for analytics, and expose a role-scoped web UI (supervisor sees all calls; agent sees own calls). Unreliable model output must be marked for human review. The system must run locally via Docker Compose and deploy to the provided VM over HTTPS.

## Assumptions

- Solo delivery on branch `yousuf-001`; that branch owns API, worker, web, evals, infra, and ops. Sync to `integration` is managed by yousuf-001.
- A valid `bn` or `mixed` call uses the same checklist prompt. A separate Bangla product, audio/STT, and audit Q&A are out of scope. Set B and Set C are on the branch and are not part of this revision.
- Model access is via an OpenAI-compatible HTTP API (key and base URL from env). Exact model id is recorded in an ADR and the evaluation report.
- Two seeded users exist for demo: one supervisor, one agent. Production refuses the example passwords (ADR 0008).
- The same `call_id` and the same body do not enqueue a second audit. A different body for that id is held and is not audited (ADR 0005).
- `customer_id` and `note` are stored. Null `customer_id` means the caller is not a customer. The note is not an instruction.

## Design

### Components

- `api/` — Rust (axum): auth, ingest, call list/detail, analytics read, health.
- `worker/` — Rust (tokio): consume RabbitMQ jobs, call model, validate audit JSON schema, write Postgres + ClickHouse.
- `web/` — React + TypeScript: login, call list, call detail with evidence highlighting, dashboard.
- `infra/` — Docker Compose (Postgres, ClickHouse, RabbitMQ, api, worker, nginx), nginx config.
- `evals/` — labelled set (≥30 unique transcripts) and a command that reports agreement per checklist item and per verdict.
- `shared/` — shared Rust types for transcripts and audit results.

### Data flow

1. Client uploads a file of transcripts. Each record is validated. A bad record is `held` with a reason and the rest of the file continues.
2. The first insert of a `call_id` publishes `{ call_id }` to RabbitMQ. An identical body is a no-op. A conflicting body is `held` and is not published.
3. The worker loads the call, selects the policy version for its Dhaka business day, redacts card numbers, PINs, and national-id digit strings, and refuses to send a request that would exceed 8,000 tokens.
4. Valid result → one audit row + ClickHouse facts (call id, agent id, day, item, verdict). Invalid output, an injected all-pass, or an over-limit call → `human_review`. No default pass.
5. The dashboard reads those ClickHouse facts. Postgres remains the system of record for calls, auth, and audit history. ClickHouse does not store transcript text, phone numbers, or card data.

### Data model (Postgres)

- `users(id, username, password_hash, role, agent_id)`
- `calls(call_id PK, agent_id, agent_name, customer_id, started_at, language, note, transcript jsonb, status, hold_reason, review_reason, attempt_count, first_outage_at, next_attempt_at, processing_started_at, created_at)`
- `audits(id, call_id FK, result jsonb, model, latency_ms, cost_usd, policy_version, prompt_version, tokens, created_at)` — append-only; a re-audit keeps earlier rows. The worker does not insert a second row for one waiting job.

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
| Same `call_id`, same body | Existing call; no new queue job |
| Same `call_id`, different body | `held` with a conflict reason; stored row unchanged; no job |
| Malformed record | `held` with a reason; the rest of the file is processed |
| Model timeout, connect failure, 408, 429, 5xx | Stay `pending` with backoff until two hours, then `failed`. No audit row (ADR 0006) |
| Other model 4xx, or invalid JSON after one repair | `human_review` |
| Injected instruction and an all-pass result, or request over 8,000 tokens | `human_review`; model not trusted and, for length, not called (ADR 0007) |
| ClickHouse write failure | Audit remains in Postgres; log the error; do not log transcript text |

## Evaluation Plan

- Build ≥30 labelled calls under `evals/labelled/` (synthetic, policy-driven, including pass/fail/N/A cases). Start from `evals/fixtures/sample-calls.json` patterns.
- The set has at least 30 unique transcripts. `greeting`, `commitment_in_policy`, and `data_handling` each include both `pass` and `fail`. `identity_check`, `issue_restated`, and `closing` also include `not_applicable`. An always-pass prompt must score below 1.0 on the items that have failures.
- Command: `cargo run -p evals` runs the same scoring path and prints agreement per checklist item and per verdict.
- README records agreement, model id, tokens, and measured cost per call. The six client labels are checked and are not edited. They are too small to be this set.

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
- Latency: 1,100 calls must finish inside a rolling 10 minutes only if service rate stays ahead of arrival. At a 5 second model round trip, one in-flight request completes 12 calls/minute, which is short of 18.4. Two in-flight requests cover the peak (24/minute) and stay under 60 requests/minute. The worker prefetch is 2.
- A two-hour model outage: uploads still insert. The worker keeps the call `pending` with backoff and writes no audit until the model succeeds once (ADR 0006). At most two model calls are in flight.
- One 4 vCPU / 8 GB VM runs Postgres, ClickHouse, RabbitMQ, API, worker, and nginx. The web app is on Cloudflare Pages, off the VM.

Measured cost is in the README evaluation report. A peak-hour load test on the VM has not been run.

## Call score

`docs/qa-policy.md` defines the call score as the number of `pass` items divided by the number of items not marked `not_applicable`. Items in human review are left out until they are settled. The API already uses that formula for a completed audit. A call in `human_review` has no score. If every item is `not_applicable`, the score is null. Client note 15 (passes divided by six) is not used.

## Out of Scope

- A separate Bangla or mixed-language product. A valid transcript in those languages still uses this checklist.
- Natural-language question box over audit data
- Audio upload and speech-to-text
- Set B and Set C, beyond keeping the provided files unchanged
- Per-item review status. Unreliable judgement still marks the whole call `human_review`.
