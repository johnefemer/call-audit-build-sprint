# Working context

- Branch: `yousuf-001` (solo). Hiring contact confirmed personal-branch delivery; optional later sync to `integration`.
- Stack defaults: RabbitMQ, JWT auth, OpenAI-compatible model via env, Postgres analytics for MVP dashboard with ClickHouse facts written by worker.
- Ops: `/health`, `/metrics`, structured JSON logs, `docs/runbook.md`.
- Eval: 30 labelled calls; latest agreement table in README (`gpt-4o-mini`).
- Out of MVP: Bangla/Q&A/audio; live host wiring pending access.
- Local entrypoints: `infra/docker-compose.yml`, `web/` Vite app, `cargo run -p evals`.
