# Changelog

## Unreleased

- Initial RFC, ADRs, AGENTS.md, and repository layout on `yousuf-001`.
- API (auth, idempotent ingest, analytics, health, metrics), worker (model audit, schema validate/repair, human_review, ClickHouse facts).
- React web: login, call list/detail with evidence highlight, upload, dashboard.
- Infra: Docker Compose, nginx, GitHub Actions scaffold, deploy + runbook docs.
- Evals: 30 labelled calls and `cargo run -p evals` agreement report.
- Submission note for solo personal-branch delivery.
- Ingest holds invalid records with a reason and continues the rest of the file.
- Review queue in the web app. Audit rows are append-only and store policy, prompt, and model versions.
- Metrics include held calls and tokens. Business days use Asia/Dhaka. Eval prints agreement per verdict.
