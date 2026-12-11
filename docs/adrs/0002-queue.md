# ADR 0002: Queue

- Status: accepted
- Deciders: b001
- Date: 2026-12-11

## Context

Upload should return before the audit finishes. Jobs must survive a model outage of up to two hours.

## Options

- Redis Streams.
- RabbitMQ.

## Decision

Use Redis Streams. The stream is `call_audit:audit.jobs`, with consumer group `workers`.

## Consequences

Delivery is at least once. The worker ignores an audit that is no longer queued or already has items. A sweeper republishes audits still queued after five minutes.
