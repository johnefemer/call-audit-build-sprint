# Working context

- Branch: `yousuf-001` (solo). Hiring contact confirmed personal-branch delivery; optional later sync to `integration`.
- Stack defaults: RabbitMQ, JWT auth, OpenAI-compatible model via env, Postgres analytics for MVP dashboard with ClickHouse facts written by worker.
- Ops: `/health`, `/metrics`, structured JSON logs, `docs/runbook.md`.
- Eval: 32 unique labelled calls; latest agreement table in README (`gpt-4o-mini`, `$0.000272` per call).
- Ingest holds bad records; review queue shows `held` and `human_review`. Audits are append-only with policy/prompt versions. Business days are Asia/Dhaka.
- Out of MVP: Bangla/Q&A/audio; live host wiring pending access. The dashboard reads ClickHouse facts. A model outage leaves the call pending for up to two hours.
- Open gaps (also in `SUBMISSION_NOTE.md`): no live URL without VM and Cloudflare secrets; peak-hour and two-hour outage not timed on a VM; eval command prints no token total (`data_handling` 0.844 is the weakest item); Set B and Set C unused; question box and audio unused; older audits show on the dashboard only after the worker writes ClickHouse facts again. Local-only rows: `LOCALTEST-HOLD`, `LOCALTEST-CONFLICT`.
- Local entrypoints: `infra/docker-compose.yml`, `web/` Vite app, `cargo run -p evals`.
