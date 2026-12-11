# ADR 0004: Rust for the API and the worker

- Status: accepted
- Deciders: yousuf-001
- Date: 2026-12-11

## Context

This delivery uses one language for the API and the worker. The task stack for this repository is Rust (axum and tokio), with a shared crate for transcript and audit types.

## Options

- Rust — matches the fixed stack, one type crate for API, worker, and evals.
- Go or Python — allowed on some versions of the public brief, and would split types from this repo's shared crate.

## Decision

Use **Rust** for both services. Shared audit validation lives in `shared/` and is called by the worker and by `evals`.

## Consequences

- Clippy and `cargo test` are the code checks (GitHub Actions `test` job).
- No second language runtime on the VM for the API or worker.
