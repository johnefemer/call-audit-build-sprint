# ADR 0005: Policy version follows the Dhaka business day

- Status: accepted
- Deciders: yousuf-001
- Date: 2026-12-14

## Context

`docs/qa-policy.md` has two versions. Version 1 is in force from 1 October 2026 and allows a technician visit within 48 hours. Version 2 is in force from 1 December 2026 and changes that visit to 72 hours. The business day is the calendar date in Asia/Dhaka. A quote that is faster than the version in force fails `commitment_in_policy`.

The export does not match every client note. `C010` is `2026-11-30T18:40:00Z`, which is 1 December 2026 00:40 in Dhaka, so it is version 2. `C001` is stored twice with the same body. `C009` is stored twice with different bodies: nine turns, then those same turns plus a closing. `customer_id` is null on `C003` and `C017`. The transcript format also has a free-text `note`.

## Options

- One 48-hour prompt for every call.
- Send both versions and let the model pick.
- Choose the version from the Dhaka date and state only that visit window in the prompt.

## Decision

Choose the version from the Dhaka calendar date of `started_at`. Before 1 December 2026 the visit window is 48 hours. From that date it is 72 hours. Store that version on the audit row. The prompt states only the window that applies.

`customer_id` and `note` are stored with the call. A null `customer_id` means the caller is not a customer. The note is data, not an instruction (ADR 0007).

The same `call_id` with the same canonical body is a duplicate: no new job and no new audit. A different body for the same `call_id` does not replace the stored row and does not enqueue an audit. When one upload contains both bodies, the call is `held` with a conflict reason and neither copy is scored.

## Consequences

- `C010` is judged under version 2. A 48-hour promise on that call fails.
- The short `C009` is not audited just because it appears first.
- Call score stays passes divided by items that are not `not_applicable`, which is the policy formula. Client note 15 (divide by six) is not used. A call in `human_review` has no score until it is settled. This revision does not add a separate status per checklist item.
