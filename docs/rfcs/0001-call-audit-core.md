# RFC 0001: Call Audit Core

- Status: draft
- Authors: b001
- Date: 2026-12-09
- Scope level: Core (1 Ingestion, 2 Audit, 5 Evaluation, deployed)

## Problem

Supervisors at Tarango Net review only a small sample of customer care calls. The system must audit every call transcript against the six-item checklist in `docs/qa-policy.md`. For each item it returns a verdict (`pass`, `fail`, `not_applicable`), the turn numbers used as evidence and a one-sentence reason. A transcript uploaded twice is audited once. A call that cannot be scored reliably is marked for human review, never guessed.

## Assumptions

The brief refers to operating constraints but gives no figures. Until the contact answers, I assume:

| # | Assumption |
|---|---|
| A1 | Volume: 10,000 calls a day, peak hour at 3x the average rate |
| A2 | An audit is ready within 2 minutes of upload (p95). Calls do not need to be audited in real time |
| A3 | Average transcript: 15 turns, about 1,200 tokens. Maximum 200 turns |
| A4 | Budget: model cost at or below USD 0.005 per call |
| A5 | `call_id` is unique per call across the provider |
| A6 | This is an individual assessment, so one engineer owns both the API and the worker |
| A7 | Transcripts in `bn` and `mixed` are accepted and audited by the same prompt. Their accuracy is reported separately |

## Sizing

- Average rate: 10,000 calls / 86,400 s = 0.12 calls/s. Peak: 0.35 calls/s.
- Model latency: about 4 s per call. Concurrency needed at peak = 0.35 x 4 = 1.4, so 4 worker tasks give a safety margin of 2.5x.
- Tokens per call: about 2,000 input (1,200 transcript + 800 policy and instructions) and about 400 output, so about 24M input and 4M output tokens a day.
- Cost: `daily cost = 24M x input price + 4M x output price`. A small model brings the cost under A4. The exact figure per call is measured in the evaluation run and reported in the README.
- Storage: about 8 KB per transcript plus 2 KB per audit, so about 100 MB a day, about 37 GB a year. A single Postgres instance covers this.
- The bottleneck is the model's rate limit and cost, not the API or the database. The design therefore puts its effort into retries, a concurrency cap and the review path.

## Design

```text
client -> Cloudflare proxy -> nginx (gateway) -> api (axum) -> Postgres (calls, audits)
                                                         \-> Redis Stream "audit.jobs"
worker (tokio, consumer group) -> LLM API -> validate -> Postgres
```

nginx is the fixed edge in the brief and acts as the API gateway: TLS from the Cloudflare origin certificate, routing by path (`/api/` to the API service, room for more services later), request size limit, rate limit per client and access logs. A separate gateway product is not added: with one backend service it adds a moving part without a benefit. Authentication stays in the API service.

Transcript source: in production, transcripts come from the contact centre platform (recording, then speech to text) and are kept in its storage or an object store. The brief asks for upload through the API, so the system ingests a JSON file in the format of `docs/qa-policy.md`. The ingestion path is the same for a later connector that pulls from the platform or receives its webhook: the connector would call the same upload logic, so idempotency already covers repeated deliveries. The transcript is stored in Postgres as `jsonb` because the worker audits it and the evidence turns are shown against it.

Data model:

- `calls(id, call_id unique, content_hash, agent_id, started_at, language, transcript jsonb, created_at)`
- `audits(id, call_id fk, status[queued|done|needs_review|failed], model, prompt_version, policy_version, latency_ms, tokens_in, tokens_out, cost_usd, created_at)`
- `audit_items(audit_id, item, verdict, evidence int[], reason)`

API:

- `POST /calls`: one call or an array. Responses: 202 with the audit id; 200 when the same content was uploaded before; 409 when a known `call_id` arrives with different content; 422 when the transcript is malformed.
- `GET /calls`, `GET /calls/{id}` (with its audit), `GET /health`

The upload is written to Postgres and the job is published in the same request. A sweeper re-queues calls that are still `queued` after N minutes, so a job lost between the database write and the stream publish is recovered.

Audit worker:

1. Builds the prompt: policy, item definitions, `not_applicable` rules and the numbered turns.
2. Calls the model with a JSON schema for structured output, temperature 0 and a 30 s timeout.
3. Validates the answer in Rust with serde and a check of business rules: exactly six items, verdicts from the enum, every evidence turn exists, the evidence for a `fail` or `pass` on an agent behaviour includes at least one agent turn, and `greeting` evidence is turn 1.
4. If validation fails, retries once with the error message in the prompt. If it fails again, marks the call `needs_review`.

## Failure Handling

| Case | Handling |
|---|---|
| Model slow | 30 s timeout, retry with backoff, at most 2 attempts, then `needs_review` |
| Model unavailable or 429 | The job stays pending in the stream and is claimed again with `XAUTOCLAIM`. Concurrency is capped |
| Model wrong (bad JSON, missing item, evidence for a turn that does not exist) | Schema and rule validation, one repair retry, then `needs_review` |
| Upload repeated | Content hash gives an idempotent 200. Same `call_id` with different content gives 409 |
| Transcript malformed | 422 with field errors. Nothing is queued |
| Worker crash | The job is not acked, so another consumer claims it. The audit write is idempotent per call |

## Evaluation Plan

- 36 synthetic calls written by me: each item is covered by at least 4 passes, 4 fails and the relevant `not_applicable` cases, plus edge cases (a faster promise than policy, identity check with only one detail, a refund promised on the call, an OTP repeated aloud). About 6 calls are `bn` or `mixed`.
- I label every call by hand against the written rules, before running the model, so the model output cannot bias the labels.
- `make eval` runs the real audit pipeline over the set and reports agreement per item, a confusion matrix, the `needs_review` rate, p50 and p95 latency and the cost per call.

## Work Split

b001: everything (API, worker, evaluation, deployment, documents).

## Out of Scope

Analytics in ClickHouse, the web app and the operations metrics (parts 3, 4 and 7) are left out to meet the Core level within the window. Audio upload and the question box are also out. A basic `/health` endpoint and structured logs are kept, because the runbook needs them. A manual deployment pipeline (GitHub Actions, `workflow_dispatch` only) is planned. A connector that pulls transcripts from a contact centre platform is out of scope; the upload path is built so that one can be added.
