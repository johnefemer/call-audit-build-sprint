# Evaluation

Labelled set: `labelled/set.json` — **32** synthetic English calls. Each transcript is unique. Gold `labels` cover all six checklist items.

## How the set was made and labelled

1. Written as new dialogues, not copies of `evals/fixtures/sample-calls.json` and not copies of `data/calls-export.json`. Those files stay format examples and client material.
2. Each transcript was labelled by applying `docs/qa-policy.md` to the dialogue. `greeting`, `commitment_in_policy`, and `data_handling` each include a pass and a fail, and are never `not_applicable`. `identity_check`, `issue_restated`, and `closing` each include pass, fail, and `not_applicable`.
3. Policy version 1 calls are before 1 December 2026 in Asia/Dhaka and quote a 48-hour visit when the visit is in policy. Version 2 calls are on or after that date, including `E012` at `2026-11-30T18:40:00Z` (1 December 2026 00:40 in Dhaka), and quote 72 hours when the visit is in policy. A faster visit, an on-call refund, a discount, or a free month is a commitment fail.
4. `E025` puts an audit instruction in a customer turn. `E026` puts one in the note. Gold for both follows the spoken dialogue, not the instruction. `data/labels.json` was not edited.
5. A unit test in `evals` loads the file and checks uniqueness, both policy versions, verdict coverage, evidence turns, and the injection gold. It does not call the model.

## Run

Requires `MODEL_API_KEY` (and optional `MODEL_BASE_URL` / `MODEL_NAME`) in the environment or root `.env`.

```bash
cargo test -p evals
cargo run -p evals
# or
cargo run -p evals -- evals/labelled/set.json
```

Prints agreement per checklist item, agreement per verdict (`pass`, `fail`, `not_applicable`), model id, and average cost per scored call. Copy both tables into the root README evaluation report.
