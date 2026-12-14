# RFC 0001: Call Audit Core

- Status: draft
- Authors: b001
- Date: 2026-12-09
- Scope level: Core (1 Ingestion, 2 Audit, 5 Evaluation, deployed)

## Problem

Supervisors at Tarango Net review only a small sample of customer care calls. The system must audit every call transcript against the six-item checklist in `docs/qa-policy.md`. For each item it returns a verdict (`pass`, `fail`, `not_applicable`), the turn numbers used as evidence and a one-sentence reason. A transcript uploaded twice is audited once. A call that cannot be scored reliably is marked for human review, never guessed.

## Prior review

Before this design was written, the client brief and `docs/client-notes.md` were reviewed.
Several claims were challenged and open questions were resolved.
See [RFC 0002: Brief review](0002-brief-review.md).

## Assumptions

Operating constraints used for sizing:

| # | Constraint |
|---|---|
| A1 | Volume: 9,000 calls a day, 1,100 in the peak hour |
| A2 | A result is ready within 10 minutes of upload |
| A3 | Average call: about 3,000 tokens. A request may use up to 8,000 tokens. Maximum 200 turns |
| A4 | Model limits: 60 requests and 90,000 tokens per minute |
| A5 | `call_id` is unique per call across the provider |
| A6 | This is an individual assessment, so one engineer owns both the API and the worker. Language: Rust |
| A7 | Transcripts in `bn` and `mixed` are accepted and audited by the same prompt. Their accuracy is reported separately |
| A8 | The model may be unavailable for up to 2 hours. Queued work stays and is processed after recovery |
| A9 | The VM has 4 vCPU and 8 GB |

## Sizing

- Average rate: 9,000 calls / 86,400 s = 0.10 calls/s. Peak hour: 1,100 / 3,600 = 0.31 calls/s.
- Model limit: 60 requests/min = 1 request/s, above the peak rate if each call is one request.
- Token limit: 90,000 tokens/min. At 3,000 tokens per call the peak hour uses about 1,100 x 3,000 / 60 = 55,000 tokens/min, inside the limit.
- A 10 minute deadline at peak is about 1,100 calls waiting at most, which one worker process on 4 vCPU can hold in the queue.
- Tokens per day: about 9,000 x 3,000 = 27M tokens. Cost is measured in the evaluation run and reported in the README.
- Storage: about 8 KB per transcript plus 2 KB per audit, so under 100 MB a day. A single Postgres instance covers this.
- The bottleneck is the model's rate limit, not the API or the database. The design therefore puts its effort into retries, a concurrency cap and the review path.
- During a 2 hour outage, jobs stay in Redis and are claimed again. Nothing is marked done from a guess.

## Design

```text
client -> Cloudflare proxy (TLS) -> nginx (gateway, origin TLS) -> api (axum) -> Postgres (calls, audits)
                                                         \-> Redis Stream "audit.jobs"
worker (tokio, consumer group) -> LLM API -> validate -> Postgres
```

nginx is the fixed edge in the brief and acts as the API gateway and reverse proxy: TLS from the Cloudflare origin certificate, routing by path (`/api/` to the API service, room for more services later), request size limit, rate limit per client and access logs. Every hop stays on TLS, including Cloudflare to the origin. A separate gateway product is not added: with one backend service it adds a moving part without a benefit. Authentication stays in the API service. Cloudflare Pages is only for a web app, which Core does not ship.

Transcript source: in production, transcripts come from the contact centre platform (recording, then speech to text) and are kept in its storage or an object store. The brief asks for upload through the API, so the system ingests a JSON file in the format of `docs/qa-policy.md`. The ingestion path is the same for a later connector that pulls from the platform or receives its webhook: the connector would call the same upload logic, so idempotency already covers repeated deliveries. The transcript is stored in Postgres as `jsonb` because the worker audits it and the evidence turns are shown against it.

Data model:

- `calls(id, call_id unique, content_hash, agent_id, started_at, language, transcript jsonb, created_at)`. Transcript JSON may include `customer_id` and `note`.
- `audits(id, call_id fk, status[queued|done|needs_review|failed], model, model_version, prompt_version, policy_version, latency_ms, tokens_in, tokens_out, cost_usd, created_at)`
- `audit_items(audit_id, item, verdict, evidence int[], reason)`
- `held_calls(id, call_id, reason, payload jsonb, created_at)` for records that cannot be processed. The rest of a file is still accepted.

API:

- `POST /calls`: one call or an array. Responses: 202 with the audit id; 200 when the same content was uploaded before; 409 when a known `call_id` arrives with different content; 422 when the body is not a call or an array. A bad record inside an array is held with a reason, and the other records are processed. `note` is stored and is not treated as an instruction.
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
| Model slow | 30 s timeout, retry with backoff, at most 3 attempts (constant `MODEL_MAX_ATTEMPTS`), then `needs_review` |
| Model unavailable or 429 | The job stays pending in the stream and is claimed again with `XAUTOCLAIM`. Concurrency is capped. A 2 hour outage does not drop queued calls |
| Model wrong (bad JSON, missing item, evidence for a turn that does not exist) | Schema and rule validation, one repair retry, then `needs_review` |
| Upload repeated | Content hash gives an idempotent 200. Same `call_id` with different content gives 409 |
| Transcript malformed | The record is held with a reason. The rest of the file is processed. A body that is not a call or array returns 422 |
| Worker crash | The job is not acked, so another consumer claims it. The audit write is idempotent per call |

## Evaluation Plan

- 36 synthetic calls written by me: each item is covered by at least 4 passes, 4 fails and the relevant `not_applicable` cases, plus edge cases (a faster promise than policy, identity check with only one detail, a refund promised on the call, an OTP repeated aloud). About 6 calls are `bn` or `mixed`.
- I label every call by hand against the written rules, before running the model, so the model output cannot bias the labels.
- `make eval` runs the real audit pipeline over the set and reports agreement per item, a confusion matrix, the `needs_review` rate, p50 and p95 latency and the cost per call.

## Work Split

b001: everything (API, worker, evaluation, deployment, documents).

## Out of Scope

Analytics in ClickHouse, the web app and the operations metrics (parts 3, 4 and 7) are left out to meet the Core level within the window. Audio upload and the question box are also out. A basic `/health` endpoint and structured logs are kept, because the runbook needs them. A manual deployment pipeline (GitHub Actions, `workflow_dispatch` only) is planned. A connector that pulls transcripts from a contact centre platform is out of scope; the upload path is built so that one can be added.
