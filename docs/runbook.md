# Runbook — Call Audit

One-page operations guide. Branch owner: `yousuf-001`.

## Health

- `GET /health` on the API (via nginx) must return 200 with DB and queue reachability flags when possible.
- Compose: `docker compose -f infra/docker-compose.yml ps`

## Useful checks

- RabbitMQ management UI (if enabled locally) or `rabbitmqctl list_queues` — watch `audit.jobs` depth.
- Postgres: calls stuck in `processing` longer than a few minutes → worker or model issue.
- ClickHouse: dashboard empty but audits exist in Postgres → CH write failures (see API/worker logs).
- `GET /metrics` — JSON counts for processed / failed / human_review / pending / processing, plus `avg_latency_ms` and `avg_cost_usd` from stored audits.

## Metrics to watch

- `GET /metrics`: `calls_processed`, `calls_failed`, `calls_held`, `calls_human_review`, `avg_latency_ms`, `avg_cost_usd`, `avg_tokens`
- Structured worker logs also emit per-call `latency_ms` and `cost_usd` on success
- Schema validation failure count (worker warn logs on repair / `human_review`)

## Common incidents

| Symptom | Likely cause | Action |
|---|---|---|
| Uploads 5xx | Postgres down | Restart `postgres`; check connection env |
| Calls stay `pending` | RabbitMQ or worker down | Restart `rabbitmq` / `worker`; check queue |
| High `human_review` | Model/schema drift | Inspect worker logs; tighten prompt; check `MODEL_NAME` |
| Dashboard zeros | CH insert failures | Check worker CH errors; replay from Postgres if needed |
| 401 on web | JWT secret mismatch / expired | Align `JWT_SECRET` across api; re-login |

## Deploy

- Step-by-step setup: [deploy.md](deploy.md) (localhost Compose/Vite and live VM + Cloudflare Pages/Actions).
- Prefer GitHub Actions → VM Compose pull/up and Cloudflare Pages for `web/`.
- Never put production secrets in git. Rotate any key that was committed by mistake; tell hiring contact.
- Rollback: previous Compose image tags / previous Pages deployment.

## Eval after audit changes

```bash
cargo run -p evals
```

Record agreement and cost in README.
