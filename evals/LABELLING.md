# Labelling guide

Labels were written by hand against `docs/qa-policy.md` before any model run.

Each call has one verdict per checklist item: `pass`, `fail`, or `not_applicable`.

- `greeting` passes only when the opening agent turn names the company and the agent.
- `identity_check` is `not_applicable` when no account information is shared or changed. Otherwise it passes only after the customer ID and one more detail.
- `issue_restated` is `not_applicable` for a wrong number. Otherwise it passes when the agent restates the issue.
- `commitment_in_policy` fails when the agent promises a faster visit, or promises a refund on the call.
- `data_handling` fails when the agent asks for or repeats a card number, PIN, password, or one-time code.
- `closing` is `not_applicable` when the caller has no issue. Otherwise it passes when the agent summarises the outcome or gives a ticket reference.

The set includes English, Bangla, and mixed calls, plus a faster promise, a partial identity check, a refund promise, and an OTP case.
