# ADR 0005: Model

- Status: accepted
- Deciders: b001
- Date: 2026-12-11

## Context

The audit needs a model choice. No model key was provided for this build.

## Options

- Call an OpenAI-compatible chat API when `LLM_API_KEY` is set.
- Use local rules when the key is empty, so the pipeline can still run.

## Decision

Use the HTTP model path when a key is present. The default model name is `gpt-4o-mini` unless `LLM_MODEL` is set. With no key, the worker uses local rules and records the model as `local-rules`.

## Consequences

Measured agreement from `cargo run -p evals` currently uses the local rules. Cost per call is 0 until a model key is used. A real model run should replace that measurement.
