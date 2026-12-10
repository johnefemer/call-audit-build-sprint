# ADR 0003: Schema-validate model audit output before persist

- Status: accepted
- Deciders: yousuf-001
- Date: 2026-03-10

## Context

The brief requires validated audit output. LLMs often omit fields, invent verdicts, or cite missing turn numbers. Persisting raw model text would corrupt analytics and the UI.

## Options

- Trust model JSON — fastest, unsafe.
- Serde types + manual checks (enums, evidence ⊆ turn numbers, non-empty reason).
- External JSON Schema draft validator crate.

## Decision

Define Rust types in `shared` for the six checklist keys and per-item `{ verdict, evidence, reason }`. After parse:

1. Reject unknown keys / missing items.
2. Verdict must be `pass` | `fail` | `not_applicable`.
3. Every evidence turn `n` must exist on the transcript.
4. Reason must be a non-empty single-line string.

On failure: one repair prompt with the validation errors; if still invalid → mark call `human_review` and do not write analytics facts.

## Consequences

- Agreement evals only count schema-valid outputs (or treat human_review as non-agreement).
- Slightly higher latency on repair path; metrics track validation failures.
