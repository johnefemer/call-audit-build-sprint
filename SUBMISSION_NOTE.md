# Submission Note

## Branch Code

`yousuf-001`

## Ownership

| Part | Owned by me | Reviewed by me |
|---|---|---|
| API service | yes | n/a (solo) |
| Audit worker | yes | n/a (solo) |
| Web app | yes | n/a (solo) |
| Analytics and dashboard | yes | n/a (solo) |
| Evaluation set and command | yes | n/a (solo) |
| Deployment and pipeline | yes | n/a (solo) |
| Logs, metrics and runbook | yes | n/a (solo) |

Solo delivery: hiring contact confirmed work lands on personal branch `yousuf-001` (no `integration` branch).

## Scope

- Language: Rust (axum, tokio) for the API and the worker. The stack for this delivery is fixed to Rust.
- Set A level: Standard (ingest, audit, analytics, web, evaluation, deployment scaffold, plus operations).
- Second set: not included. This delivery is Set A on `yousuf-001`.

## Pull Requests

- Authored: none yet (system lives on `yousuf-001`).
- Reviewed: n/a (solo).

## Work Not Merged

Hiring contact confirmed personal-branch delivery. The full system (API, worker, web, infra, evals, docs) is on `yousuf-001` and is not required to merge into `integration` for this submission path. Candidate may sync later if asked.

## Run Instructions

```bash
cp .env.example .env   # set MODEL_API_KEY locally; never commit .env
docker compose -f infra/docker-compose.yml up --build
cd web && npm install && npm run dev
```

- API via nginx: `http://localhost:8080` — `/health`, `/metrics`
- Checks: `cargo test` and `cargo run -p evals`
- Deploy paths: `docs/deploy.md`

## Evaluation Result

Labelled set: `evals/labelled/set.json` (30 synthetic calls; labelling notes in `evals/README.md`).

Measured with `cargo run -p evals` on this branch (29/30 scored; `E025` model HTTP failure):

| Checklist item | Agreement |
|---|---|
| greeting | 1.000 |
| identity_check | 0.655 |
| issue_restated | 0.655 |
| commitment_in_policy | 1.000 |
| data_handling | 0.862 |
| closing | 0.759 |

- Model: `gpt-4o-mini`
- Cost per scored call: `$0.000265`
- The same command now also prints agreement per verdict (`pass`, `fail`, `not_applicable`). That table is not in the run above; re-run `cargo run -p evals` to fill it.

Full table also in root `README.md`.

## AI Tools

- Cursor (Composer / agent) for scaffold and implementation.
- AI log: `docs/ai-log/yousuf-001.md`
- Instruction file: `AGENTS.md`

## Known Gaps

- Live HTTPS deploy (VM + Cloudflare Pages) is still waiting on hostnames and Actions secrets. In-repo: Compose, nginx, and a test/clippy workflow.
- Dashboard aggregates from Postgres; ClickHouse facts are written by the worker.
- Call score is an assumption (applicable-item pass rate). The policy file has no numeric score.
- Model failures retry three times, then `failed`, without a two-hour wait queue.
- Per-verdict eval numbers need one more measured run.
- Optionals deferred: Bangla/mixed UX, audit Q&A box, audio/STT.

## Decisions I Would Revisit

1. Read analytics from ClickHouse once insert reliability is proven.
2. Requeue with backoff across a multi-hour model outage instead of three in-process retries.
