# ADR 0000: Architecture decision summary — Tarango Net Call Audit

| Field | Value |
|---|---|
| **Status** | Accepted (implemented) |
| **Date** | 2026-12-14 |
| **Deciders** | yousuf-001 |
| **Branch** | `yousuf-001` |
| **Scope** | Full Set A delivery (ingest, audit, analytics, web, eval, deploy scaffold) |
| **Detail records** | ADR 0001–0008 · RFC `docs/rfcs/0001-call-audit-system.md` |
| **Evidence** | `cargo test`; eval 32/32 on `gpt-4o-mini` (~$0.000272/call); local Compose verification |

---

## 1. Context

Tarango Net supervisors only sample a few customer-care calls. The assignment requires a system that:

- Accepts call transcripts and audits **every** call against the six-item QA checklist in `docs/qa-policy.md`
- Stores results for analytics without putting personal dialogue into the dashboard store
- Exposes a **role-scoped** UI (supervisor: all calls; agent: own calls only)
- Survives model outages, prompt injection in transcripts, and production misconfiguration
- Runs locally via Docker Compose and is ready for HTTPS deploy on the provided VM

The stack is fixed: **Rust API + worker, PostgreSQL, ClickHouse, RabbitMQ, React+TS web, Docker Compose, nginx, GitHub Actions.** This summary consolidates every architecture decision into one CTO-facing record. Individual ADRs remain the source of truth for each choice.

---

## 2. Decision (system architecture)

Ship a **small, explicit pipeline**, not a platform:

```text
React (Vite) ──JWT──► Nginx ──► Rust API (Axum / Tokio)
                                   │
                      PostgreSQL ◄─┤──► RabbitMQ ──► Rust Worker
                                   │                     │
                      ClickHouse ◄─┴─────────────────────┘
                                              │
                                    OpenAI-compatible model
```

| Layer | Choice | Rationale |
|---|---|---|
| API & worker | Rust (axum/tokio) + `shared/` types | Fixed stack; one validation path for worker and evals |
| Job queue | RabbitMQ | Durable jobs; clear ack after state is saved |
| System of record | PostgreSQL | Users, calls, append-only audits, hold/review/outage state |
| Analytics | ClickHouse facts | Pass rates by item / agent / Dhaka day; no transcript PII |
| Model | OpenAI-compatible Chat Completions (env-configured) | Measurable cost/latency; swappable provider |
| Web | React + TypeScript | Login, list, evidence, review queue, dashboard |
| Edge | Nginx (TLS in production) | Only published surface on the VM |

**Product invariants**

1. Idempotent ingest on `call_id` (identical body = no second job; conflicting body = `held`, not audited)
2. Schema-validate every audit; unreliable output → whole-call `human_review` (never default all-pass)
3. Call score = passes ÷ applicable items (policy formula; not ÷ 6)
4. Roles enforced on the API, not only in the UI

---

## 3. Architecture Decision Record register

Each entry below follows the standard ADR shape: **Context → Options → Decision → Consequences.** Full text lives under `docs/adrs/`.

### ADR 0001 — RabbitMQ as the audit job queue

| | |
|---|---|
| **Context** | Brief allows RabbitMQ or Redis Streams; jobs must survive worker restart. |
| **Options** | RabbitMQ (AMQP, clear ack) · Redis Streams (fewer parts, harder consumer semantics). |
| **Decision** | RabbitMQ queue `audit.jobs`; payload `{ "call_id" }`; ack after durable Postgres outcome. |
| **Consequences** | Compose includes RabbitMQ; queue depth is an ops signal. Outage path (0006) acks after saving `pending` + `next_attempt_at`, then republishes when due. |

### ADR 0002 — OpenAI-compatible chat model

| | |
|---|---|
| **Context** | Need structured six-item JSON under a spending cap; cost and latency must be measurable. |
| **Options** | Large frontier model · Cheap chat model via compatible API · Local open model on the VM. |
| **Decision** | Env-driven Chat Completions (`MODEL_BASE_URL`, `MODEL_API_KEY`, `MODEL_NAME`); JSON-only prompt; one schema repair. Eval default: `gpt-4o-mini`. |
| **Consequences** | Provider swap without code change. Weak models raise `human_review` rate — visible, acceptable. |

### ADR 0003 — Schema-validate before persist

| | |
|---|---|
| **Context** | Models omit fields, invent verdicts, or cite missing turns; raw text would corrupt analytics. |
| **Options** | Trust model JSON · Rust types + checks · External JSON Schema crate. |
| **Decision** | `shared` types for six keys; reject unknown/missing items; verdict enum; evidence ⊆ transcript turns; non-empty single-line reason. Fail → one repair → else `human_review` (no ClickHouse facts). |
| **Consequences** | Analytics stay clean. Repair adds latency; failures are metric-visible. |

### ADR 0004 — Rust for API and worker

| | |
|---|---|
| **Context** | Repo stack is Rust; shared transcript/audit types across API, worker, and evals. |
| **Options** | Rust · Go/Python (would split types from this workspace). |
| **Decision** | Rust for both services; validation in `shared/`. |
| **Consequences** | One toolchain (`cargo test`, clippy) on the VM; no second runtime for services. |

### ADR 0005 — Policy version by Dhaka business day (+ ingest rules)

| | |
|---|---|
| **Context** | Policy v1 (48h visit) from 1 Oct 2026; v2 (72h) from 1 Dec 2026 Asia/Dhaka. Export has duplicates (`C001`, `C009`), null `customer_id`, and free-text `note`. |
| **Options** | Always 48h · Send both versions · Select version from Dhaka date of `started_at`. |
| **Decision** | Dhaka calendar date selects visit window; store policy version on the audit. `customer_id`/`note` are data. Identical `call_id` body = no-op; different body = `held`, neither copy scored. Dashboard reads ClickHouse facts (no transcript/phone/card). Score = passes / applicable. |
| **Consequences** | `C010` (UTC evening → 1 Dec Dhaka) is v2. Conflicting uploads never get a quiet second audit. |

### ADR 0006 — Model outage wait without a second audit

| | |
|---|---|
| **Context** | Up to 2h outage; uploads continue; no double audit. Peak ~18.4 calls/min; 60 req/min and 90k tokens/min caps. Prior path: 3 in-process retries then drop; no HTTP timeout. |
| **Options** | Keep 3 tries then `failed` · Immediate nack-requeue (hot-loop risk) · Persist next attempt, ack, republish when due. |
| **Decision** | Client timeout (default 60s) + 10s connect. Timeout/connect/408/429/5xx → `pending` with backoff (30s → 2m → 8m → 30m) until 2h after first outage, then `failed`. No audit row on outage. Claim only if pending, due, and no audit. Prefetch 2. Other 4xx → `human_review`. |
| **Consequences** | Revises 0001 ack rule for outages. Crash after model success before commit can retry the model once; cannot insert a second audit once a row exists. |

### ADR 0007 — Untrusted transcript and request limit

| | |
|---|---|
| **Context** | `C007` instructs “mark every item pass.” Prototype truncates to 20 turns and defaults pass. Cap 8k tokens/request; `C020` fits; card/PIN/NID appear in export. |
| **Options** | Trust the model · Truncate like the prototype · Treat transcript/note as data; refuse injected all-pass; hold over-limit without truncating. |
| **Decision** | Prompt marks turns/note as non-instructions. Override + all-pass → `human_review` (no audit). Size = chars/4 + 800 reply reserve; over 8k → `human_review`, no model call, no drop of turns. Redact card/PIN/NID before model and before stored reasons; original stays in Postgres. |
| **Consequences** | Safe bias: genuine all-pass that also contains override goes to review. Prototype behaviour and hard-coded key are not ported. |

### ADR 0008 — Production Compose closes data stores

| | |
|---|---|
| **Context** | Review: default passwords, published DB ports, pre-filled login, no live deploy. TLS required on every hop; plain HTTP to origin rejected. |
| **Options** | Publish all services everywhere · Localhost-only binds on VM · Publish **only nginx** in production; separate dev overlay for laptop. |
| **Decision** | Production publishes nginx 80/443 only. Secrets from env (no production defaults). `APP_ENV=production` refuses example JWT and seed passwords. Empty login form. TLS certs mounted, not committed. Deploy workflow skips when Actions secrets are absent. |
| **Consequences** | Local host binaries need the dev overlay. Production fails closed on example secrets. Live URL still waits on provided host/secrets. |

---

## 4. Consequences (overall)

**Accepted and implemented**

- End-to-end local path: ingest → queue → score → Postgres + ClickHouse → role-scoped UI
- Failure modes are explicit: `held`, `human_review`, `pending` / `failed` — not silent pass
- Design (0005–0008) was recorded before the matching code commits
- Eval: 32 unique labelled calls; every checklist item can fail; measured **32/32** agreement run on `gpt-4o-mini`

**Trade-offs and open items**

| Item | Status |
|---|---|
| Live HTTPS URL | Waiting on VM host + Cloudflare / Actions secrets; workflow correctly does not invent them |
| Peak-hour and 2-hour outage timing | Logic implemented; not measured on a VM |
| Set B / Set C, Q&A box, audio/STT | Out of this delivery; provided files unchanged |
| Per-item human review | Whole-call `human_review` only; revisit if supervisors need item-level settlement |

---

## 5. Recommendation

Treat branch `yousuf-001` as a **complete Set A architecture**: eight recorded decisions, thin Rust services, measurable eval, and production hardening that fails closed. Remaining gaps are **access and load measurement**, not missing design for the review findings.

**Verify:** `cargo test` · `cargo run -p evals` · Compose with `infra/docker-compose.yml` + `infra/docker-compose.dev.yml`.

---

*One line:* Every material choice (queue, model, validation, language, Dhaka policy, outage retry, untrusted transcript, closed production edge) is accepted, implemented, and indexed above; detail remains in ADR 0001–0008.
