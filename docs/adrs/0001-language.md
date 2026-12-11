# ADR 0001: Language

- Status: accepted
- Deciders: b001
- Date: 2026-12-11

## Context

The API and the worker must use one language: Rust, Go, or Python. The language choice earns no points of its own.

## Options

- Rust, already started for this repository.
- Go.
- Python.

## Decision

Keep Rust with axum and tokio. The shared types, validation, and database layer were already in Rust.

## Consequences

The live session has to change Rust code. A later rewrite to another language would throw away the current checks.
