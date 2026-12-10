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
| [docs/BRIEF.md](docs/BRIEF.md) | Scope, fixed stack, deliverables |
| [docs/SUBMISSION.md](docs/SUBMISSION.md) | Branches, PRs, freeze rules |
| [docs/qa-policy.md](docs/qa-policy.md) | Checklist, service policy, transcript format |
| [data/sample-calls.json](data/sample-calls.json) | Format examples including new-connection calls (not the eval set) |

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

Measured run: **29/30** calls scored (`E025` failed on a transient model HTTP error). Model: **gpt-4o-mini**. Average cost per scored call: **$0.000265**.

| Checklist item | Agreement |
|---|---|
| greeting | 1.000 (29/29) |
| identity_check | 0.655 (19/29) |
| issue_restated | 0.655 (19/29) |
| commitment_in_policy | 1.000 (29/29) |
| data_handling | 0.862 (25/29) |
| closing | 0.759 (22/29) |

## Known gaps

- Optionals deferred: Bangla/mixed UX, audit Q&A box, audio/STT.
- Live VM / Cloudflare Pages / Actions secret wiring depends on provided access (Compose + workflow scaffold are in-repo).
- Dashboard pass-rate reads Postgres for MVP; worker also writes ClickHouse facts for later scale.
- Model hard-failures mark the call `failed` without multi-attempt requeue/backoff (schema failures use repair → `human_review`).
- Eval agreement is weaker on `identity_check` / `issue_restated`; next step would be prompt/few-shot tightening and richer fail/N/A examples.

## Branches

| Branch | Use |
|---|---|
| `main` | Task brief and data (read only) |
| `integration` | Shared system (optional later sync) |
| `yousuf-001` | Personal branch — active development and submission |
