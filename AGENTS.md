# Instructions for AI Coding Tools

This file guides any AI coding tool working in this repository. Branch code: `b001`.

## Scope

Core level: 1 Ingestion, 2 Audit, 5 Evaluation, deployed. Design is in `docs/rfcs/0001-call-audit-core.md`. Decisions are in `docs/adrs/`.

## Layout

```text
api/       Rust API service (axum)
worker/    Rust audit worker (tokio)
shared/    Rust crate with shared types, schema and validation
evals/     labelled set and the evaluation command
infra/     Docker Compose, nginx
docs/      rfcs/, adrs/, ai-log.md, runbook.md
```

## Do Not

- Edit the provided files in `docs/BRIEF.md`, `docs/SUBMISSION.md`, `docs/qa-policy.md`, `data/` or `templates/`.
- Commit secrets, keys, tokens, server addresses or names of people. Use the branch code. Keep `.env.example` with empty values.
- Push to `main`, open a pull request, or rewrite pushed history.
- Start a new Postgres or Redis. Use the existing local containers through environment variables.

## Work in Small Steps

- Build one small feature at a time. Each feature ends with passing checks and one commit.
- Never put several features or a large change in one commit.
- Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test` before each commit.

## Commit Format

The title uses `type(scope): summary`: lower case type, no full stop, at most 72 characters. Then one blank line. Then one or more short lines, each starting with `- ` and describing one change.

```text
feat(api): accept call uploads

- Add POST /calls for a single call or an array
- Validate speaker, language and turn order
- Return 422 with field errors for malformed transcripts
```

Types: `feat`, `fix`, `test`, `docs`, `refactor`, `chore`, `ci`. Scopes: `api`, `worker`, `shared`, `evals`, `infra`, `docs`, `rfc`, `adr`.

Write commit messages the way a person would: plain words, short lines, saying what changed and why it matters. No filler, no marketing words, no long dashes (use a colon, a comma or a new line). No co-author or attribution lines in commits.

## Code Rules

- Rust stable, edition 2021. Errors with `thiserror` in libraries and `anyhow` in binaries. Logs with `tracing` in JSON.
- SQL migrations with `sqlx`, checked in under `api/migrations/`.
- Every model output is validated by `shared` before it is stored. A call that fails validation after the retry goes to `needs_review`.
- Configuration comes from environment variables only.
