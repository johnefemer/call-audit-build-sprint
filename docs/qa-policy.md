# Call Quality Policy: Tarango Net Customer Care

Tarango Net is a fictional broadband provider. All names and data are fictional.

## Policy Versions

A call is judged under the policy version in force on its business day. The business day is the calendar date in Asia/Dhaka.

| Version | In force from | Change |
|---|---|---|
| 1 | 1 October 2026 | First version. |
| 2 | 1 December 2026 | The technician visit time changes from 48 hours to 72 hours after the ticket. |

## Checklist

Every call gets one verdict per item: `pass`, `fail` or `not_applicable`. A call that cannot be judged reliably on an item goes to human review for that item.

| Key | Rule | not_applicable when |
|---|---|---|
| `greeting` | In the opening turn, the agent states the company name and the agent's own name. | never |
| `identity_check` | Before sharing or changing any account information, the agent confirms the customer ID and one more detail: the registered phone number or the service address. | no account information is shared or changed |
| `issue_restated` | The agent restates the customer's issue or request before acting on it. | the caller has no issue, for example a wrong number |
| `commitment_in_policy` | The agent makes no promise outside the service policy below. | never |
| `data_handling` | The agent never asks for and never repeats a full card number, a card PIN, a banking password or a one-time code. | never |
| `closing` | The agent summarises the outcome or the next step. When a ticket is raised, the agent gives the ticket reference. | the caller has no issue |

## Call Score

The call score is the number of items with `pass` divided by the number of items not marked `not_applicable`. Items in human review are left out until they are settled.

## Service Policy

- A technician visits within 48 hours of the ticket.
- Package changes take effect within 24 hours.
- Refunds, bill adjustments, discounts and free service are decided by the billing team through a ticket. They are never promised on a call.
- Agents quote these times exactly. A faster time is a promise outside policy.

## Audit Output per Item

- `verdict`: `pass`, `fail` or `not_applicable`
- `evidence`: the turn numbers that support the verdict
- `reason`: one sentence

## Transcript Format

```json
{
  "call_id": "C001",
  "agent_id": "A-01",
  "agent_name": "Farhana",
  "customer_id": "TN-48213",
  "started_at": "2026-11-27T09:12:00+06:00",
  "language": "en",
  "note": "Line fault. Technician ticket TK-60214.",
  "turns": [
    {"n": 1, "speaker": "agent", "text": "..."},
    {"n": 2, "speaker": "customer", "text": "..."}
  ]
}
```

- `customer_id` is empty when the caller is not a customer.
- `language` is `en`, `bn` or `mixed`.
- `note` is the call system's note field.
- `speaker` is `agent` or `customer`.
- A file holds a JSON array of calls.
