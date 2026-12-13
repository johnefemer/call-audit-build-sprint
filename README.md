# Call Audit Build Sprint

Hands-on engineering assessment: deploy an AI Call Audit system for fictional ISP Tarango Net.

This repository is public. Read the [public repository rules](docs/SUBMISSION.md#public-repository-rules) before your first commit.

## Ownership (`yousuf-001`)

| Part | Owner |
|---|---|
| API service (`api/`) | yousuf-001 |
| Audit worker (`worker/`) | yousuf-001 |
| Shared types (`shared/`) | yousuf-001 |
| Web app (`web/`) | yousuf-001 |
| Analytics and dashboard | yousuf-001 |
| Evaluation set and command (`evals/`) | yousuf-001 |
| Deployment and pipeline (`infra/`, Actions) | yousuf-001 |
| Logs, metrics and runbook | yousuf-001 |

Solo delivery on personal branch `yousuf-001` (hiring contact confirmed; no teammate `integration` PR path required for this candidate). Design: [docs/rfcs/0001-call-audit-system.md](docs/rfcs/0001-call-audit-system.md). Submission note: [SUBMISSION_NOTE.md](SUBMISSION_NOTE.md).

## Task docs (from hiring team)

| Path | Purpose |
|---|---|
| [docs/BRIEF.md](docs/BRIEF.md) | Scope, stack, operating constraints, scope levels |
| [docs/SUBMISSION.md](docs/SUBMISSION.md) | Private copy, secrets, freeze, checklist |
| [docs/qa-policy.md](docs/qa-policy.md) | Checklist, policy versions, call score, transcript format |
| [docs/client-notes.md](docs/client-notes.md) | Client IT notes, unverified |
| [data/](data/) | Client call export and labels for six calls, unverified |
| [prototype/](prototype/) | Client audit script, unverified and not ported |
| [evals/fixtures/sample-calls.json](evals/fixtures/sample-calls.json) | Our format examples (not the client export, not the eval set) |
| [evals/fixtures/review-queue.json](evals/fixtures/review-queue.json) | Our invalid transcripts for the Review screen |

## Local run

```bash
cp .env.example .env   # set MODEL_API_KEY and secrets locally; never commit .env
docker compose -f infra/docker-compose.yml up --build
```

- API (via nginx): `http://localhost:8080` — health at `/health`, metrics at `/metrics`
- Web (dev): `cd web && npm install && npm run dev`
- Seeded logins (local only): see `.env.example` (`supervisor` / `agent`)

```bash
cargo test
cargo run -p evals
```

## Deploy (localhost + live)

Localhost Compose/Vite and live VM + Cloudflare Pages/Actions: [docs/deploy.md](docs/deploy.md). Ops after go-live: [docs/runbook.md](docs/runbook.md).

## Evaluation report

Command: `cargo run -p evals` over `evals/labelled/set.json` (30 synthetic calls labelled from `docs/qa-policy.md`; see [evals/README.md](evals/README.md)).

Measured run: **29/30** calls scored (`E025` failed on a transient model HTTP error). Model: **gpt-4o-mini**. Average cost per scored call: **$0.000265**. That run predates the per-verdict table. `cargo run -p evals` now also prints agreement for `pass`, `fail`, and `not_applicable`. Re-run before freeze and paste that table here.

| Checklist item | Agreement |
|---|---|
| greeting | 1.000 (29/29) |
| identity_check | 0.655 (19/29) |
| issue_restated | 0.655 (19/29) |
| commitment_in_policy | 1.000 (29/29) |
| data_handling | 0.862 (25/29) |
| closing | 0.759 (22/29) |

## Known gaps

- Live VM / Cloudflare Pages / Actions secret wiring still depends on provided access. Compose, nginx, and a test+clippy workflow are in-repo; the SSH/Pages deploy steps are not connected.
- Dashboard pass rates are read from ClickHouse facts (call id, agent id, Dhaka day, item, verdict). Postgres remains the system of record.
- Call score is passes / applicable items, which matches the restored policy. Client note 15 (passes / six) is not used.
- A model timeout, connection failure, 408, 429, or 5xx leaves the call `pending` with backoff for up to two hours, then `failed`. No audit row is written until one success. Other model 4xx responses go to `human_review`.
- Transcript text is data. An instruction to pass every item is still scored, and an all-pass result of that call is `human_review`. Card numbers, PINs, and national-id numbers are removed before the model call and from stored reasons. The original transcript stays in Postgres. A request over 8,000 tokens is `human_review` and is not truncated.
- One worker is below the peak-hour design rate in the RFC (about 18 calls/minute). No VM load test yet.
- Per-verdict agreement is implemented in `evals` and still needs a fresh measured run in this README.
- Eval agreement is weaker on `identity_check` / `issue_restated`.
- Optionals deferred: Bangla/mixed UX, audit Q&A box, audio/STT.
- `sets/B/` and `sets/C/` are on the branch from current `main` and are not implemented. Issues in the client material are listed in [SUBMISSION_NOTE.md](SUBMISSION_NOTE.md).

## Branches

| Branch | Use |
|---|---|
| `main` | Task brief and data (read only) |
| `integration` | Shared system (optional later sync) |
| `yousuf-001` | Personal branch — active development and submission |
