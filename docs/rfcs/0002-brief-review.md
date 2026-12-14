# RFC 0002: Brief review — challenged assumptions and open questions

Before writing any design or code we reviewed `docs/client-notes.md`,
`docs/BRIEF.md`, `data/calls-export.json`, and `data/labels.json`.
Several client claims and brief constraints needed scrutiny.

---

## 1. Claims we challenged

| # | Client claim (client-notes.md) | Issue found | Decision |
|---|---|---|---|
| 1 | "Export holds no personal data." | `calls-export.json` contains `agent_name` ("Farhana", "Rakib") in every record. Names are personal data. | Treat agent names as PII. Mask them before sending to the model (see plan 16). Log only `agent_id`, not `agent_name`. |
| 2 | "queue delivers each message exactly once." | Redis Streams XREADGROUP does not guarantee exactly-once delivery under crashes or slow consumers. PEL entries can be redelivered. | Implement idempotent processing: `claimed` state prevents double-audit. `XAUTOCLAIM` is used only for genuinely stale entries. |
| 3 | "model JSON mode always returns valid output. No check needed." | LLM output can be incomplete, malformed, or semantically invalid (wrong fields, missing keys, evidence for turns that do not exist). Accepting it blindly corrupts audit data. | Validate every model response with `validate_audit_result`. Retry up to `MODEL_MAX_ATTEMPTS` on parse failure. Mark `needs_review` on persistent failure. |
| 4 | "Cloudflare already encrypts the traffic, so plain HTTP from Cloudflare to the server is fine." | Cloudflare Flexible SSL leaves the origin hop unencrypted. An attacker on the same network can read session tokens and audit data. | Reject this claim. Use Cloudflare Full (Strict) with an origin certificate so every hop is TLS. Documented in infra. |
| 5 | "Role check can live in the web app. The API is internal and only the web app calls it." | Any HTTP client can call the API. Trusting the web app to enforce roles means the API is unprotected if the app has a bug or is bypassed. | Enforce roles and permissions in the API on every request. The web app gets the same response a blocked client would. |
| 6 | "Call score = passed items / 6." | `not_applicable` items are neither pass nor fail. Dividing by 6 always understates performance for calls where some items genuinely do not apply. | Score = passed / (passed + failed). `not_applicable` items are excluded from the denominator. |
| 7 | "Port the prototype in prototype/ as it is." | The prototype mixes instructions and transcript text in a single string, allowing a malicious transcript to override audit rules (prompt injection). Its scoring logic also does not validate model output. | Reject the prototype. Build a new prompt with explicit delimiters and checklist definitions (plan 16). |

---

## 2. Open questions asked before design

The following were identified as ambiguous in the brief. Answers are recorded in `docs/rfcs/0001-call-audit-core.md`.

| Question | Answer / assumption made |
|---|---|
| Does `customer_id` appear in the transcript text, or only in the metadata field? | Both — customers sometimes read their ID aloud. Mask both. |
| What happens to a call that arrives during a model outage? | It stays `queued` in the DB and Redis. The sweeper re-enqueues stale entries after 5 minutes. |
| Is the `note` field sanitised before it reaches the system? | No. Agents type it freely. Treat as untrusted. |
| Does the 10-minute SLA start at upload or at the start of the call? | Upload time. The API returns before the audit starts. |
| Are held records counted in the daily 9,000? | Yes. They are uploaded but not audited. |

---

## 3. Assumptions we made explicit

- Timestamps are in Asia/Dhaka (UTC+6). Policy version is determined by the business-day boundary in that zone.
- A call is immutable after upload. A second upload of the same `call_id` with different content is a conflict (422).
- `agent_id` is the canonical identity for ownership. `agent_name` is display-only and treated as PII.
- The model is external and untrusted. Its output is validated before storage.
- Authentication lives in the API, not in the proxy or the web app.
