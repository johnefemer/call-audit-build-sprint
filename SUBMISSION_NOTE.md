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

Solo delivery: hiring contact confirmed work lands on personal branch `yousuf-001` (no teammate PR review into `integration` for this candidate).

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

Full table also in root `README.md`.

## AI Tools

- Cursor (Composer / agent) for scaffold and implementation.
- AI log: `docs/ai-log/yousuf-001.md`
- Instruction file: `AGENTS.md`

## Known Gaps

- Live VM / Cloudflare Pages / Actions secrets wiring depends on provided access (Compose + workflow scaffold are in-repo).
- Dashboard aggregates from Postgres for MVP; ClickHouse facts are written by the worker for later scale.
- Optionals deferred: Bangla/mixed UX, audit Q&A box, audio/STT.
- Worker marks model hard-failures as `failed` without multi-attempt backoff requeue (repair path covers schema failures → `human_review`).

## Decisions I Would Revisit

1. Read analytics from ClickHouse in the API once insert reliability is proven, instead of Postgres fallback.
2. Add limited requeue/backoff for transient model 5xx before marking `failed`.
