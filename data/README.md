# Data

All data is fictional.

| File | Content |
|---|---|
| `calls-export.json` | Call records exported by the Tarango Net call system, as received from the client. The format is in [docs/qa-policy.md](../docs/qa-policy.md#transcript-format). |
| `labels.json` | Verdicts from the client's quality team for six calls in the export. |

## Labels Format

```json
[
  {
    "call_id": "C001",
    "labels": {
      "greeting": {"verdict": "pass", "evidence": [1]},
      "identity_check": {"verdict": "pass", "evidence": [3, 4, 5, 6]}
    }
  }
]
```

Each labelled call has one entry per checklist item.

## Use

- Upload `calls-export.json` through your API to load the system.
- `labels.json` is too small to be an evaluation set. Your own labelled set of at least 30 calls is part of the task. You may include these six calls.
- Do not edit either file. If you find a problem in the data, report it in your submission note and handle it in your system.
