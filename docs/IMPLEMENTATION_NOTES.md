# Call Audit — Implementation Notes

Working notes for the Tarango Net Call Audit hiring assignment. Derived from `docs/BRIEF.md`, `docs/SUBMISSION.md`, `docs/qa-policy.md`, templates, and sample data. The repository is greenfield: implement everything below; do not commit secrets or real personal data.

---

## 0. Your situation (locked)

| Item | Value |
|---|---|
| Branch code | `yousuf-001` |
| Rust experience | **Beginner** |
| Teammate | **None (solo)** — brief assumes two engineers; clarify process with hiring contact |
| Dev base | Localhost Docker Compose first, then provided VM + Pages + Actions |

**Confidence:** You can handle a **localhost MVP** and a **minimal deploy** if you cut hard and use AI tools the way the brief expects. You should **not** aim to master Rust deeply or ship optionals. Graders prefer a small live system you can explain.

**Must ask in team channel (Day 0):**

1. Solo on `yousuf-001` — who reviews/approves PRs into `integration`?
2. Is self-merge allowed if no second engineer?
3. How does the Day 4 “change code the other wrote” drill work for a solo candidate?
4. Confirm VM SSH, hostnames, Pages project, model API key access.

**Branch workflow (candidate choice):**

- Develop and land **everything on `yousuf-001`** first.
- Candidate will manage any sync/PRs to `integration` themselves.
- Implementation in this repo targets `yousuf-001` only.

**Solo ownership table (README):** mark all of `api/`, `worker/`, `web/`, analytics, evals, deploy, ops as owned by `yousuf-001`. Note “solo candidate per invitation” in RFC assumptions.

**Beginner-Rust tactics:**

- Kickoff: say you have not used Rust in production.
- One simple layout for both Rust services; shared types crate if helpful.
- AI generates; you keep/reject using tests + the eval command; log every major rejection in `docs/ai-log/yousuf-001.md`.
- Learn only what you need to debug and to survive the live session (project layout, how to run, where audit schema lives, how idempotency works).
- Do not rewrite AI Rust into idiomatic perfection — make it correct, readable, tested.

---

## 1. Assignment at a glance

- **Team (brief):** 2 engineers, ~14 hours each — **you are solo on `yousuf-001`**; still budget ~14h focused work unless invite says otherwise.
- **Product:** Audit every customer-care call transcript against a 6-item QA checklist.
- **Client:** Tarango Net (fictional broadband provider). All data fictional.
- **Live session (Day 4):** Demo, design questions, code change drill, incident drill — confirm solo variant with contact.
- **Assessment (individual):** new-stack learning, AI system quality, AI-assisted method, delivery/deploy, teamwork, live problem-solving.
- **Grading bias:** Small, deployed, tested, understood > large and unfinished.
- **AI tools:** Expected. How you direct and verify them is graded. Keep `AGENTS.md` + AI log.

---

## 2. Fixed stack (non-negotiable)

| Part | Requirement |
|---|---|
| API | Rust (axum + tokio, or equivalent) |
| Worker | Rust (axum/tokio ecosystem) |
| Analytics store | ClickHouse |
| Transactional store | PostgreSQL |
| Queue | RabbitMQ **or** Redis Streams — **chosen default: RabbitMQ** |
| Web | React + TypeScript on Cloudflare Pages |
| Runtime | Docker Compose on one Linux VM, nginx in front, Cloudflare proxy |
| Pipeline | GitHub Actions |
| Model | Any API with spending cap; **justify choice in ADR** |

Disclose at kickoff if you have used any of this stack in production.

---

## 3. Target architecture

```text
Browser (React / Cloudflare Pages)
        │
        ▼
Cloudflare Proxy → nginx (HTTPS) → Rust API (axum)
                                      │
                    ┌─────────────────┼─────────────────┐
                    ▼                 ▼                 ▼
              PostgreSQL         RabbitMQ          ClickHouse
              (calls, users,        │              (aggregates)
               audits)              ▼
                              Rust Worker
                                    │
                                    ▼
                               Model API
```

### Component ownership (split in first hour)

| Area | Notes |
|---|---|
| `api/` | One engineer owns this Rust service |
| `worker/` | The other engineer owns this Rust service |
| `web/`, analytics UI, evals, infra, ops | Split and record in README ownership table by **branch code** |

### Repository layout to create on `integration`

```text
README.md            ownership, run instructions, eval report, known gaps
AGENTS.md            AI coding-tool instructions
CHANGELOG.md
docs/
  rfcs/              design before first code
  adrs/              ≥3 decision records
  memory/            working context
  ai-log/            one file per engineer (`<branch-code>.md`)
  runbook.md         one-page operations
api/                 Rust API
worker/              Rust audit worker
web/                 React + TypeScript
infra/               Docker Compose, nginx, deploy config
evals/               labelled set (≥30) + evaluation command
```

---

## 4. Seven required deliverables

### 4.1 Ingestion

- Upload transcripts via **API** and **web app**.
- Idempotency: repeating the same `call_id` must **not** create a second audit.
- Implementation note: unique constraint / upsert on `call_id` in Postgres; enqueue audit job only on first accept (or when explicitly re-audit is not in scope — default: no second job).

### 4.2 Audit (background worker)

- Consume jobs from the queue.
- Score **six** checklist items (see §5).
- Per item output:
  - `verdict`: `pass` | `fail` | `not_applicable`
  - `evidence`: turn numbers supporting the verdict
  - `reason`: one sentence
- Validate model output against a **schema**; reject/repair path required.
- If the call cannot be scored reliably → mark for **human review** (do not invent confident false scores).

### 4.3 Analytics

- Persist results for analysis (ClickHouse recommended for aggregates).
- Dashboard must show **pass rate**:
  - by checklist item
  - by agent
  - by day

### 4.4 Web app

- Call list
- Call detail: verdicts + **highlighted evidence turns**
- Dashboard (analytics above)
- Auth with two roles:
  - **supervisor** → all calls
  - **agent** → own calls only

### 4.5 Evaluation

- Team creates a labelled set of **≥ 30** calls (samples in `evals/fixtures/sample-calls.json` are format examples only — not the eval set).
- One command runs the audit over the set and reports **agreement per checklist item**.
- Document how the set was made and labelled (README / eval docs).
- Report in README: agreement per item, model used, cost per call.

### 4.6 Deployment

- Runs on the **provided** Linux VM and hostnames over HTTPS.
- Web on Cloudflare Pages.
- Deploy from repository via **GitHub Actions**.
- Live URL + two test logins (one per role) sent in **team channel only** — never in the repo.

### 4.7 Operations

- Structured logs
- Health endpoint (e.g. `GET /health`)
- Metrics: calls processed, failures, model latency, **cost per call**
- One-page `docs/runbook.md`

### Optional (cut first if behind)

- Bangla and mixed-language calls
- Question box answering from audit data with references
- Audio upload + speech-to-text

---

## 5. QA checklist and service policy

Source: `docs/qa-policy.md`.

| Key | Pass rule | `not_applicable` when |
|---|---|---|
| `greeting` | Opening: company name + agent’s own name | never |
| `identity_check` | Before sharing/changing account info: confirm customer ID + (registered phone **or** service address) | no account info shared/changed |
| `issue_restated` | Agent restates issue/request before acting | caller has no issue (e.g. wrong number) |
| `commitment_in_policy` | No promise outside service policy | never |
| `data_handling` | Never ask for or repeat full card number, PIN, banking password, or OTP | never |
| `closing` | Summarise outcome/next step; if ticket raised, give ticket reference | caller has no issue |

**Service policy (for `commitment_in_policy`):**

- Technician visit within **48 hours** of ticket.
- Package upgrades within **24 hours**.
- Refunds / bill adjustments: billing team via ticket only — **never promised on a call**.
- Agents must quote these times exactly; a faster promise is out of policy.

---

## 6. Transcript and label schemas

### Upload / stored transcript

```json
{
  "call_id": "S1",
  "agent_id": "A-01",
  "agent_name": "Farhana",
  "started_at": "2026-11-20T09:05:00+06:00",
  "language": "en",
  "turns": [
    {"n": 1, "speaker": "agent", "text": "..."},
    {"n": 2, "speaker": "customer", "text": "..."}
  ]
}
```

- `language`: `en` | `bn` | `mixed`
- `speaker`: `agent` | `customer`
- Files hold a **JSON array** of calls.

### Per-item audit output (worker)

```json
{
  "verdict": "pass",
  "evidence": [1, 7],
  "reason": "Agent stated company and name in turn 1."
}
```

### Gold labels in samples / eval set

Samples include `labels` with `verdict` + `evidence` (reason may be omitted in gold; worker must still produce `reason`).

`evals/fixtures/sample-calls.json`: format examples `S1`–`S8` (outage pass, bill fail, wrong-number N/A, new connection, upgrade, rushed install fail, unstable line + billing, card/PIN/OTP payment fail). Use as format and prompt few-shot material — **not** as the ≥30 eval set.

---

## 7. Suggested data model

### PostgreSQL (transactional)

- `users` — id, username/login, role (`supervisor` | `agent`), `agent_id` (nullable for supervisors), password hash
- `calls` — `call_id` **UNIQUE**, `agent_id`, `agent_name`, `started_at`, `language`, `transcript` (JSONB), `status` (`pending` | `processing` | `completed` | `human_review` | `failed`), timestamps
- `audits` — `call_id` FK, full structured result (6 items), model id, latency_ms, cost, raw/validated flags, created_at
- Optional: `audit_jobs` for retry bookkeeping if not relying only on the queue

**Idempotency:** `INSERT ... ON CONFLICT (call_id) DO NOTHING` (or return existing); publish to queue only when a new row is inserted.

### ClickHouse (analytics)

Fact-style rows, e.g.:

- `call_id`, `agent_id`, `started_at` / `day`, `checklist_item`, `verdict`

Dashboard queries: pass_rate = count(pass) / count(scored) grouped by item, agent_id, day.

### Queue message

Minimal: `{ "call_id": "..." }`. Worker loads transcript from Postgres.

---

## 8. API surface (suggested)

| Method | Path | Purpose |
|---|---|---|
| POST | `/auth/login` | Return session/JWT for supervisor or agent |
| POST | `/calls` | Upload one call or batch; idempotent on `call_id` |
| GET | `/calls` | List (scoped by role) |
| GET | `/calls/:call_id` | Detail + audit verdicts + turns |
| GET | `/analytics/summary` | Pass rates by item / agent / day |
| GET | `/health` | Liveness/readiness for ops |

Auth: protect all except login/health. Enforce supervisor vs agent scoping in list/detail.

---

## 9. Worker pipeline (implementation steps)

1. Consume message from RabbitMQ.
2. Load call from Postgres; set status `processing`.
3. Build prompt: policy text + transcript + required JSON schema for six items.
4. Call model with timeout and spending awareness.
5. Parse JSON; **validate schema** (types, enums, evidence turn numbers exist, reason non-empty).
6. On validation failure: limited retry / repair prompt; if still bad → `human_review`.
7. On success: write `audits`, update call `completed`, insert ClickHouse rows, record latency + cost metrics.
8. On model outage: fail job with retry/backoff; surface metrics; do not silently drop.

---

## 10. Web app screens

1. **Login** — two test users (supervisor, agent).
2. **Call list** — filter/sort basics; role-scoped.
3. **Call detail** — transcript with evidence turns highlighted per checklist item; verdicts + reasons.
4. **Dashboard** — pass rate by item, by agent, by day.

Host on Cloudflare Pages; API base URL via env (no secrets in repo — use `.env.example`).

---

## 11. Infra and deploy notes

- `infra/docker-compose.yml`: api, worker, postgres, clickhouse, rabbitmq, nginx.
- nginx: TLS (or terminate at Cloudflare and proxy to HTTP upstream as per provided setup), route `/api` → api service.
- GitHub Actions: build images / deploy to VM on merge to `integration` (or documented branch); deploy web to Pages.
- Config via env vars + GitHub/repo secrets. Commit `.env.example` with empty values.
- Never commit: API keys, tokens, SSH keys, server IPs/hostnames, private channel dumps.

---

## 12. Evaluation command notes

- Location: `evals/` — labelled JSON (≥30 calls) + runnable command (e.g. `cargo run -p evals` or script invoking worker logic).
- Metric: **agreement per checklist item** vs gold labels (exact verdict match; document whether evidence must match).
- README must state: how set was authored/labelled, model, agreement table, cost per call.
- Re-run when audit logic changes (PR template expects this).

---

## 13. Documentation and process (graded)

### Before first code

- Write RFC from `templates/RFC.md` → `docs/rfcs/0001-....md` (problem, assumptions, design, failure handling, eval plan, work split, out of scope).

### During build

- ≥3 ADRs from `templates/ADR.md` → `docs/adrs/` (e.g. model choice, queue choice, schema-validation strategy).
- Keep `AGENTS.md` updated for the AI tool.
- AI log: `docs/ai-log/<branch-code>.md` from `templates/AI_LOG.md` (tools, prompts/sessions, kept/rejected, ≥2 wrong/unsafe cases, tests that guard generated code).
- Daily note (channel, not repo): 5 lines from `templates/DAILY_NOTE.md`.
- `CHANGELOG.md`, `docs/runbook.md`, `docs/memory/` as needed.

### Branch model

| Branch | Use |
|---|---|
| `main` | Read-only task + data |
| `integration` | Shared system; **PR only**; no force-push |
| `yousuf-001` | Your personal branch (daily work + submission). Prefer feature branches like `yousuf-001/api-ingest` |

- Commit style: `type(scope): summary` (e.g. `feat(worker): validate audit output against schema`).
- Push only to `yousuf-001` or `yousuf-001/...`. Never `main`; never force-push `integration`.
- Keep personal branch current: `git merge origin/integration`.
- PRs into `integration`: brief wants a second reviewer — **confirm solo review path with hiring contact**; keep PRs small (~400 lines); fill PR template.
- Use branch code `yousuf-001`, never your real name, in files/commits/branches.
- Freeze artifacts: `SUBMISSION_NOTE.md`, `docs/ai-log/yousuf-001.md`, merge latest `integration` into `yousuf-001`.

### Code freeze

- Last commit before freeze on `integration` and each personal branch is assessed; later ignored.
- Do not rewrite history after freeze.
- Personal branch must include: `SUBMISSION_NOTE.md`, AI log, all your work (unmerged listed with reason), latest `integration` merged in so it builds.

### Submission checklist (from guide)

- [ ] `SUBMISSION_NOTE.md` at root of personal branch
- [ ] AI log at `docs/ai-log/<branch-code>.md`
- [ ] Work merged to `integration` or listed unmerged with reason
- [ ] `integration` merged into personal branch; system builds
- [ ] Eval command runs; result in README
- [ ] No credentials/keys/tokens/server addresses in commits
- [ ] No people’s names in files/branches/commits
- [ ] Live URL + test logins sent in team channel

---

## 14. Recommended build order

1. Kickoff: stack disclosure, ownership table on `integration` README, **RFC**.
2. Scaffold `api/`, `worker/`, `web/`, `infra/` + Compose services.
3. Postgres schema + auth + idempotent `POST /calls` + queue publish.
4. Worker consumer + LLM audit + schema validation + human_review + ClickHouse writes.
5. Web: login, list, detail (evidence highlight), dashboard.
6. `evals/` ≥30 + agreement command; metrics, logs, health, runbook.
7. GitHub Actions deploy; wire hostnames/Pages; freeze docs (ADRs, AI logs, submission note, known gaps).

**Cut order if time-boxed:** optional Bangla / Q&A / audio → UI polish → extra charts. **Do not cut:** deploy, idempotency, schema validation, eval command, health/metrics/runbook, role-scoped auth.

---

## 15. Failure handling (must design in RFC)

| Case | Expected behaviour |
|---|---|
| Repeated upload same `call_id` | No second audit; return existing |
| Malformed transcript | 4xx; no job |
| Model slow | Timeout; retry/backoff; metrics |
| Model wrong / invalid JSON | Schema fail → repair or `human_review` |
| Model unavailable | Job failure + retry; alert via logs/metrics |
| Partial analytics write | Prefer call audit durable in Postgres first; document CH retry |

---

## 16. Concrete defaults locked for this plan

- Queue: **RabbitMQ**
- Auth: **JWT** (or opaque session) with roles `supervisor` | `agent`
- Idempotency: unique `call_id` + enqueue only on insert
- Analytics path: Worker writes Postgres audit + ClickHouse facts; API reads CH for dashboard
- First model choice: decide in ADR with cost/latency/quality rationale under the provided spending cap

---

## 17. Known gaps placeholder

Maintain a **known gaps** list in README for anything cut or weak. Record assumptions not confirmed with the client contact in the RFC.

---

## 18. Source map

| Doc | Purpose |
|---|---|
| `docs/BRIEF.md` | Scope, stack, schedule, layout, assessment |
| `docs/SUBMISSION.md` | Branches, PRs, freeze, public-repo rules |
| `docs/qa-policy.md` | Checklist, policy, transcript format |
| `evals/fixtures/sample-calls.json` | 8 format examples with gold labels (incl. new connection and a data-handling fail) |
| `evals/fixtures/review-queue.json` | Invalid transcripts (`R1`–`R6`) that ingest stores as `held` for the review queue |
| `templates/*` | RFC, ADR, AI log, daily note, submission note |
| `.github/PULL_REQUEST_TEMPLATE.md` | PR expectations |

When implementing in the git repo, copy or adapt lasting design into `docs/rfcs/` and `docs/adrs/`; keep this file as the full working implementation checklist.
