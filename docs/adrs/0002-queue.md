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

Delivery is at least once. The worker claims an audit into `processing` before it runs the model, so two consumers do not audit the same row. Stuck `processing` rows older than three minutes return to `queued`. Bad stream entries are acked. The stream is trimmed with approximate `MAXLEN`. A sweeper republishes audits still queued after five minutes.
