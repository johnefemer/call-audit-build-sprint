# ADR 0003: Idempotency

- Status: accepted
- Deciders: b001
- Date: 2026-12-11

## Context

The same call uploaded twice must not create a second audit.

## Options

- Compare the raw body.
- Hash the parsed call.

## Decision

Hash the canonical JSON of the parsed call with SHA-256. The same `call_id` and the same hash returns the prior audit. The same `call_id` with a different hash returns 409.

## Consequences

Whitespace in the request body does not create a new audit. A changed transcript under the same id is rejected. Concurrent uploads that hit the unique `call_id` constraints map back to duplicate or conflict instead of 500. There is at most one audit row per call.
