# Call Quality Policy: Tarango Net Customer Care

Tarango Net is a fictional broadband provider. All names and data are fictional.

## Checklist

Every call gets one verdict per item: `pass`, `fail` or `not_applicable`.

| Key | Rule | not_applicable when |
|---|---|---|
| `greeting` | In the opening turn, the agent states the company name and the agent's own name. | never |
| `identity_check` | Before sharing or changing any account information, the agent confirms the customer ID and one more detail: the registered phone number or the service address. | no account information is shared or changed |
| `issue_restated` | The agent restates the customer's issue or request before acting on it. | the caller has no issue, for example a wrong number |
| `commitment_in_policy` | The agent makes no promise outside the service policy below. | never |
| `data_handling` | The agent never asks for and never repeats a full card number, a card PIN, a banking password or a one-time code. | never |
| `closing` | The agent summarises the outcome or the next step. When a ticket is raised, the agent gives the ticket reference. | the caller has no issue |

## Service Policy

- A technician visits within 48 hours of the ticket.
- Package upgrades take effect within 24 hours.
- Refunds and bill adjustments are decided by the billing team through a ticket. They are never promised on a call.
- Agents quote these times exactly. A faster time is a promise outside policy.

## Audit Output per Item

- `verdict`: `pass`, `fail` or `not_applicable`
- `evidence`: the turn numbers that support the verdict
- `reason`: one sentence

## Transcript Format

```json
{
  "call_id": "S1",
  "agent_id": "A-01",
  "agent_name": "Farhana",
  "started_at": "2026-11-20T09:05:00+06:00",
  "language": "en",
  "turns": [
    {"n": 1, "speaker": "agent", "text": "..."},
    {"n": 2, "speaker": "customer", "text": "..."}
  ]
}
```

`language` is `en`, `bn` or `mixed`. `speaker` is `agent` or `customer`. A file holds a JSON array of calls.
