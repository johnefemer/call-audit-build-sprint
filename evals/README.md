# Evaluation

Labelled set: `labelled/set.json` — **30** synthetic English calls with gold `labels` for all six checklist items.

## How the set was made and labelled

1. Started from transcript patterns in `evals/fixtures/sample-calls.json` (format + policy scenarios).
2. Expanded to 30 synthetic calls covering pass / fail / `not_applicable` mixes for identity, issue restatement, and closing; greeting, commitment, and data-handling keep clear pass cases for MVP scoring.
3. Gold labels were assigned by applying `docs/qa-policy.md` rules to each transcript (verdict + evidence turn numbers). Reasons are required from the model, not from gold.
4. This set is **not** the sample-calls file; samples remain format examples only.

## Run

Requires `MODEL_API_KEY` (and optional `MODEL_BASE_URL` / `MODEL_NAME`) in the environment or root `.env`.

```bash
cargo run -p evals
# or
cargo run -p evals -- evals/labelled/set.json
```

Prints agreement per checklist item, agreement per verdict (`pass`, `fail`, `not_applicable`), model id, and average cost per scored call. Copy both tables into the root README evaluation report.
