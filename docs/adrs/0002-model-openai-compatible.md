# ADR 0002: OpenAI-compatible chat model for audits

- Status: accepted
- Deciders: yousuf-001
- Date: 2026-03-10

## Context

Audits need structured JSON (six checklist items with verdict, evidence, reason). The provided key has a spending cap. Model choice must be justified and measurable (latency, cost per call).

## Options

- Large frontier model — best agreement, higher cost/latency.
- Small/cheap chat model via OpenAI-compatible API — lower cost, may need stricter schema repair.
- Local open model — no key spend, harder on a single VM for this sprint.

## Decision

Use an **OpenAI-compatible Chat Completions API** configured by env (`MODEL_BASE_URL`, `MODEL_API_KEY`, `MODEL_NAME`). Default target for evals: a cost-efficient GPT-class model (e.g. `gpt-4o-mini` or the model named in the provided access note). Prompt asks for JSON only; worker validates against schema and may run one repair pass.

## Consequences

- Cost and latency are recorded per call for metrics and the README eval report.
- Provider can be swapped without code changes beyond env.
- Weak models increase `human_review` rate — acceptable and observable.
