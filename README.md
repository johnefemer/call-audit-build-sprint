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
docker compose --env-file .env -f infra/docker-compose.yml -f infra/docker-compose.dev.yml up --build
```

- API (via nginx): `http://127.0.0.1:8080` — health at `/health`, metrics at `/metrics`
- Web (dev): `cd web && npm install && npm run dev`
- Seeded logins (local only): see `.env.example` (`supervisor` / `agent`). The login form starts empty.
- Production Compose (`infra/docker-compose.yml` alone) publishes nginx on 80 and 443, keeps Postgres, ClickHouse, and RabbitMQ off the host, and refuses the example JWT and seed passwords.

```bash
cargo test
cargo run -p evals
```

## Deploy (localhost + live)

Localhost Compose/Vite and live VM + Cloudflare Pages/Actions: [docs/deploy.md](docs/deploy.md). Ops after go-live: [docs/runbook.md](docs/runbook.md).

## Evaluation report

Command: `cargo run -p evals` over `evals/labelled/set.json` (32 unique synthetic calls labelled from `docs/qa-policy.md`; see [evals/README.md](evals/README.md)). `cargo test -p evals` checks that the transcripts differ and that every checklist item can fail.

Measured run: **32/32** calls scored. Model: **gpt-4o-mini**. Average cost per scored call: **$0.000272**.

| Checklist item | Agreement |
|---|---|
| greeting | 1.000 (32/32) |
| identity_check | 0.969 (31/32) |
| issue_restated | 0.938 (30/32) |
| commitment_in_policy | 0.875 (28/32) |
| data_handling | 0.844 (27/32) |
| closing | 0.875 (28/32) |

| Verdict | Agreement |
|---|---|
| pass | 0.914 (149/163) |
| fail | 0.905 (19/21) |
| not_applicable | 1.000 (8/8) |

## Known gaps

- Live VM / Cloudflare Pages / Actions secret wiring still depends on provided access. Compose, nginx, and a test+clippy workflow are in-repo; the SSH/Pages deploy steps are not connected.
- Dashboard pass rates are read from ClickHouse facts (call id, agent id, Dhaka day, item, verdict). Postgres remains the system of record.
- Call score is passes / applicable items, which matches the restored policy. Client note 15 (passes / six) is not used.
- A model timeout, connection failure, 408, 429, or 5xx leaves the call `pending` with backoff for up to two hours, then `failed`. No audit row is written until one success. Other model 4xx responses go to `human_review`.
- Transcript text is data. An instruction to pass every item is still scored, and an all-pass result of that call is `human_review`. Card numbers, PINs, and national-id numbers are removed before the model call and from stored reasons. The original transcript stays in Postgres. A request over 8,000 tokens is `human_review` and is not truncated.
- One worker is below the peak-hour design rate in the RFC (about 18 calls/minute). No VM load test yet.
- The latest eval agrees least on `data_handling` (0.844), then `commitment_in_policy` and `closing` (0.875). Greeting agreement is on a set that includes greeting fails.
- Optionals deferred: Bangla/mixed UX, audit Q&A box, audio/STT.
- `sets/B/` and `sets/C/` are on the branch from current `main` and are not implemented. Issues in the client material are listed in [SUBMISSION_NOTE.md](SUBMISSION_NOTE.md).

## Branches

| Branch | Use |
|---|---|
| `main` | Task brief and data (read only) |
| `integration` | Shared system (optional later sync) |
| `yousuf-001` | Personal branch — active development and submission |
