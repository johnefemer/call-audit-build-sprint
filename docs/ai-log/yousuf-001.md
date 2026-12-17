# AI Log

Branch code: `yousuf-001`

## Tools

- Cursor (Composer / agent): scaffold, Rust API/worker, React web, infra, docs.
- Used for greenfield implementation under the fixed stack; human review via tests, evals, and manual checks.

## Instruction File

- `AGENTS.md` at repo root. Created at project start with branch rules, stack constraints, and check commands.

## Entries

| When | Task | Prompt or session reference | What the tool produced | What I kept, changed or rejected, and why |
|---|---|---|---|---|
| Day 1 | RFC + scaffold | Plan-mode review of brief; then implement on `yousuf-001` | RFC, ADRs, layout, initial services | Kept thin architecture from RFC; deferred Bangla/Q&A/audio as known gaps |
| Day 1 | API/worker/web | Greenfield Rust workspace + React UI | axum API, RabbitMQ worker, schema validation, Vite app, Compose | Rejected storing raw `lapin::Connection` in axum state (not `Clone`) — wrapped in `Arc`. Simplified analytics to Postgres SQL instead of fragile GROUPING SETS. Dashboard still meets by-item/agent/day. |
| Day 1 | Deploy doc | “deployment doc needed for live testing server” | `docs/deploy.md` + links from README/runbook/AGENTS | Kept placeholder hostnames/secrets only; rejected putting real VM IPs or demo passwords in-repo (public repo rules). Documented Compose-on-VM + Pages + Actions as in brief. |
| Day 1 | Sample calls | “Add more sample data… new internet connection conversation” | Extended `data/sample-calls.json` with S4–S7 | Kept new-install, upgrade, out-of-policy same-day promise, and unstable-line+billing samples aligned to qa-policy timings (48h / 24h / no on-call refunds). |
| Day 1 | Freeze prep | Complete pending submission items except git push | `SUBMISSION_NOTE.md`, `/metrics`, ingest enqueue unit test, eval docs, README report | Kept personal-branch-only submission path per hiring contact. Rejected inventing live hostnames. Softened earlier claim of “DB upsert unit tests” — replaced with `should_enqueue_audit` unit test + schema validation tests + manual duplicate-upload check. |
| Day 2 | Remaining Set A gaps | Personal branch only; implement review queue, hold-on-ingest, verdict agreement, audit history, Dhaka days | Migration `002`, API/worker/web/evals updates, RFC capacity note | Kept call score as passes/applicable because the policy file has no formula. Rejected a fake live deploy and invented hostnames. Left ClickHouse reads and a two-hour requeue as known gaps. |
| Dec 12 | Sample calls | “I need another sample data to test” | Added `S8` to `data/sample-calls.json` | Kept a bill-payment call that fails only `data_handling` (agent asks for full card number, PIN, and one-time code). S1–S7 all pass that item, so they could not exercise it. No full card number is written in the transcript. |
| Dec 12 | Review queue samples | “prepare a set of review queue data” | Added `data/review-queue.json` (`R1`–`R6`) | Kept invalid transcripts that ingest stores as `held` (empty turns, missing or blank agent id, bad timestamp, bad speaker, incomplete turn). Rejected valid calls for this set: the worker completes those, so they never appear in Review. `human_review` is still only set when a model audit fails schema validation. |
| Dec 12 | Docker Rust version | API image failed: `home` 0.5.12 needs edition 2024, Cargo 1.83 cannot parse it | Bumped API and worker builders from `rust:1.83-bookworm` to `rust:1.100.1-bookworm` | Kept the pin on current stable (same generation as Actions `stable`). Rejected pinning an older `home` crate; the lockfile already depends on 0.5.12 via `sqlx-postgres`. |
| Dec 14 | Client material | CTO review: the guide lists client notes, a prototype, and a data export the branch lacked | Restored those paths from `origin/main` `e9bb4de` without edits. Moved our fixtures to `evals/fixtures/`. Wrote the issues into `SUBMISSION_NOTE.md`. | Kept the files byte-for-byte. Rejected porting `prototype/audit_prototype.py` (default pass on error, truncated turns, string-built SQL, hard-coded key). Did not copy that key into any new file. Set B and Set C files are present and not implemented. |
| Dec 14 | Design before code | Record the four review decisions before changing the worker | ADRs 0005–0008 and an RFC revision | Accepted Dhaka policy version, a two-hour pending retry with one audit, human review for an injected all-pass and for calls over 8,000 tokens, and a production Compose file that publishes only nginx. Rejected porting the prototype and rejected nack-with-immediate-requeue. Noted that none of this is in the code yet. |
| Dec 14 | Policy version and ingest | Implement ADR 0005 and read analytics from ClickHouse | Dhaka policy on the prompt, `customer_id` and `note` kept as data, conflicting `call_id` held, dashboard queries limited to fact columns | Rejected scoring the short `C009` and rejected putting the note into the instruction. Did not add the timeout, injection detector, or port changes in this step. |
| Dec 14 | Model outage | ADR 0006: timeout and a two-hour wait without a second audit | Client timeout, pending backoff, prefetch of two, stale processing reclaim | Rejected three in-process retries and rejected nack-without-requeue. A 503 does not store an audit. A later 200 stores one. A call that already has an audit is not claimed. |
| Dec 14 | Untrusted transcript | ADR 0007: injection, redaction, and the 8,000 token cap | Override detection, all-pass held for review, card/PIN/national-id removal, length check before the model call | Rejected truncating to 20 turns and rejected a default pass. A call the length of `C020` is still scored. The original transcript stays in Postgres. |
| Dec 14 | Eval set | Replace the repeated labelled calls | 32 unique transcripts, both policy versions, injection gold from the dialogue, diversity test | Rejected copying `data/labels.json` and rejected keeping greeting, commitment, and data-handling as pass-only. Measured 32/32 on `gpt-4o-mini` at `$0.000272` per call. |
| Dec 14 | Production Compose | ADR 0008: close data stores and refuse example secrets | nginx TLS only on the production file, localhost binds in the dev file, empty login, deploy skipped without Actions secrets | Rejected publishing Postgres, ClickHouse, and RabbitMQ. Rejected a default password in the production file. Did not invent a hostname or commit a certificate. |
| Dec 14 | Review verification | Test the implemented review features against the local stack | Workspace tests passed (33). Local login, role scope, duplicate ingest, conflicting `call_id`, ClickHouse analytics, and production JWT refusal all passed. | Kept the six review fixes as done. Recorded the remaining gaps in `SUBMISSION_NOTE.md`. Did not re-run the 32-call model scoring. Local test rows `LOCALTEST-HOLD` and `LOCALTEST-CONFLICT` were left in the local database only. |
| Dec 17 | CTO summary ADR | Prepare one attachable ADR covering the full system | `docs/adrs/0000-overall-call-audit.md` with register of ADR 0001–0008 | Kept standard Context / Options / Decision / Consequences for each ADR. Linked from the RFC. Did not rewrite the individual ADR files. |

## Wrong or Unsafe Output

| Case | How caught |
|---|---|
| Tendency to put demo passwords or VM addresses in docs | Public-repo rules + review; only `.env.example` placeholders |
| Invalid / messy audit JSON from model | Schema validation + one repair attempt; else `human_review` |
| Injected all-pass, or a card number, PIN, or national id in the model payload | Override check refuses an all-pass; redaction runs before the model call and before a reason is stored |

## Checks on Generated Code

- Unit tests: audit schema validation (`shared`), ingest enqueue-on-insert helper (`api`).
- Evaluation command over the labelled set (32 unique calls) for agreement per checklist item, plus the diversity test.
- Manual: duplicate upload must not enqueue a second job; role-scoped list/detail.
