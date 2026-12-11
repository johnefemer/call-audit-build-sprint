# Submission Note

## Branch Code

`b001`

## Ownership

| Part | Owned by me | Reviewed by me |
|---|---|---|
| API service | yes | |
| Audit worker | yes | |
| Web app | yes | |
| Analytics and dashboard | yes | |
| Evaluation set and command | yes | |
| Deployment and pipeline | yes | |
| Logs, metrics and runbook | yes | |

## Pull Requests

- Authored: none. This branch is the individual submission.
- Reviewed: none.

## Work Not Merged

All current work is on this branch. Nothing was pushed to `integration`.

## Run Instructions

```bash
cargo test --workspace
cargo run -p api
cargo run -p worker
cargo run -p evals
cd web && npm install && npm run dev
```

Fill `.env` from `.env.example`. The local database is Postgres. Redis is required for the queue.

## Evaluation Result

`cargo run -p evals` scores the 36 labelled calls with the local rules used when no model key is set. Agreement is printed per item. Cost per call is 0 for that path. A model key is needed before reporting model cost.

## AI Tools

An AI coding assistant was used. The log is `docs/ai-log/b001.md`.

## Known Gaps

- The backend is not yet running on the free VM, and the web app is not yet on Cloudflare Pages.
- Metrics for latency and cost are stored per audit, without a separate metrics endpoint.
- Without a model key, audits use local rules rather than a hosted model.
- nginx needs an origin certificate on the server before HTTPS can start.

## Decisions I Would Revisit

- Local rules are a fallback, not a substitute for a measured model run.
- The agent token is bound to one agent id from the environment. A later version should issue one token per agent.
