# ADR 0001: Use RabbitMQ as the audit job queue

- Status: accepted
- Deciders: yousuf-001
- Date: 2026-03-10

## Context

The brief allows RabbitMQ or Redis Streams between the API and the audit worker. The queue must support durable jobs so a worker restart does not drop pending audits.

## Options

- RabbitMQ — mature AMQP, clear ack/nack, good Docker image, widely documented with Rust (`lapin`).
- Redis Streams — fewer moving parts if Redis is already present; consumer groups need careful idempotency.

## Decision

Use **RabbitMQ** with a single `audit.jobs` queue. Message body is `{ "call_id": "..." }`. Worker acks only after Postgres audit write (or human_review mark) succeeds.

## Consequences

- Compose includes a RabbitMQ service; ops must monitor the queue depth (runbook).
- Slightly more infra than Redis Streams, but ack semantics are simpler for a zero-Rust solo MVP.
