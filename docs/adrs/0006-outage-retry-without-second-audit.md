# ADR 0006: Wait out a model outage without a second audit

- Status: accepted
- Deciders: yousuf-001
- Date: 2026-12-14

## Context

The brief allows a model outage of up to two hours. Uploads continue, calls wait, and no call is audited twice. The model limits are 60 requests and 90,000 tokens a minute, and 8,000 tokens per request. Peak arrival is about 18.4 calls a minute, and a result is due within 10 minutes of upload.

The worker retries three times in-process, then marks the call `failed` and nacks the message with `requeue: false`. The HTTP client has no timeout. ADR 0001 said the worker acks only after a successful audit or a human-review mark. That rule drops the call on an outage.

## Options

- Keep the three in-process tries, then `failed`.
- Nack with `requeue: true` immediately. That hot-loops and can exceed the request cap.
- Save a next-attempt time, ack the message, and publish again when the call is due.

## Decision

Use a client timeout (`MODEL_TIMEOUT_SECS`, default 60 seconds) and a 10-second connect timeout.

Timeouts, connection failures, HTTP 408, 429, and 5xx are outages. Leave the call `pending`, increment the attempt count, and set `next_attempt_at` with backoff (30 seconds, then 2, 8, and 30 minutes) until two hours after the first outage failure. Write no audit row. Ack the queue message only after that state is saved. A worker tick publishes calls that are due.

A conditional claim allows the model call only when the call is `pending`, due, and has no audit row. A redelivery before `next_attempt_at`, or after an audit exists, is acked and skipped. After two hours the call is `failed` with a reason and is not retried.

Other 4xx responses are not outages. They go to `human_review` with the reason. Schema repair stays one attempt, then `human_review`, and is not this path.

The worker keeps at most two model calls in flight so a 5-second round trip can stay ahead of peak arrival without passing 60 requests a minute.

## Consequences

- ADR 0001 still chooses RabbitMQ. Its ack rule does not apply to an outage: the outage path acks after saving `pending` and `next_attempt_at`.
- A crash after the model returns, and before the audit row is committed, can call the model again. It cannot insert a second audit once one row exists.
- Implemented in the worker. The HTTP client times out. An outage leaves the call `pending` until two hours have passed. A call that already has an audit is not scored again.
