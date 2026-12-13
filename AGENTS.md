# AGENTS.md — Call Audit Build Sprint

Instructions for AI coding tools working in this repository.

## Branch and identity

- Active personal branch: `yousuf-001`.
- Use branch code `yousuf-001` in docs and ownership tables. Never use people’s real names.
- Do not commit secrets, API keys, tokens, private keys, or server addresses.
- Do not push to `main`. Integration sync is handled by the candidate.

## Product constraints

- Fixed stack: Rust API + worker (axum/tokio), PostgreSQL, ClickHouse, RabbitMQ, React+TS web, Docker Compose, nginx, GitHub Actions.
- QA rules and transcript format: `docs/qa-policy.md`.
- Idempotent ingest on `call_id`. Schema-validate every audit. Unreliable → `human_review`.
- Roles: `supervisor` (all calls), `agent` (own calls only).
- Prefer a small deployed system over unfinished scope. Optionals (Bangla, Q&A, audio) are out of MVP.

## Layout

```text
api/ worker/ shared/ web/ infra/ evals/ docs/
```

## How to change code

1. Read the RFC (`docs/rfcs/0001-call-audit-system.md`) and relevant ADRs before large changes.
2. Keep Rust services thin and explicit; avoid clever abstractions.
3. Add or update tests when changing ingest, auth scoping, or audit validation.
4. If audit scoring logic changes, rerun the evaluation command and note the result.
5. Log meaningful AI sessions in `docs/ai-log/yousuf-001.md` (what was kept, changed, or rejected).

## Local run (target)

```bash
cp .env.example .env   # fill locally; never commit .env
docker compose --env-file .env -f infra/docker-compose.yml -f infra/docker-compose.dev.yml up --build
```

Web: `web/` via Vite. API health: `/health`. Ops metrics: `/metrics`.

Deploy (localhost + live VM/Pages/Actions): `docs/deploy.md`.

## Checks

- `cargo test` in the workspace
- Eval command under `evals/` for agreement per checklist item
- Manual: upload sample call twice → second must not create a new audit job
