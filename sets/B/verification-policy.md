# Face Verification Policy: Tarango Net Customer Care

Tarango Net is a fictional broadband provider. All names and data are fictional.

## 1. When Face Verification Is Required

| Change | Face verification |
|---|---|
| Change of account owner | Required |
| Router sent to an address that is not on the account | Required |
| Refund to a mobile wallet that is not on the account | Required |
| Any other change | Not used |

## 2. Consent

Before enrolment the agent reads the consent text to the customer and records the answer, the time and the agent ID. A customer who does not consent is not enrolled and uses the service centre route in section 5.

Consent text: "Tarango Net will keep a mathematical template of your face to confirm your identity before changes to your account. We do not keep your photo. You can ask us to delete the template at any time."

## 3. Verification Steps

1. The customer claims an account by customer ID.
2. The identity document number matches the customer record, and the face on the document matches the live face.
3. A liveness check confirms that a live person is in front of the camera.
4. The live face is compared with the template of the claimed account only.
5. The result is verified only when steps 2, 3 and 4 all pass.

Three failed attempts on one account within 24 hours lock face verification for that account for 24 hours.

## 4. Retention

| Data | Kept |
|---|---|
| Enrolment photos | Deleted within 24 hours of making the template |
| Face template | While the account is active. Deleted within 7 days of account closure or of a request. |
| Verification attempt record (result, reasons, time, agent, scores) | 2 years |

## 5. Fallback

A customer who is not verified, or who did not consent, visits a service centre with the identity document. Staff check the document in person.

## 6. Audit

Each verification attempt stores the captured photo for 90 days so that disputes can be reviewed.

## Customer Record Format

`data/customers.json` holds one record per customer:

```json
{
  "customer_id": "TN-10001",
  "name": "Fictional Name",
  "nid": "1234567890",
  "status": "active",
  "closed_on": null,
  "consent": {"given": true, "at": "2026-11-02T10:15:00+06:00", "agent": "A-07"},
  "enrolled": true
}
```

- `nid` is the national identity document number: exactly 10 digits, unique per person.
- `status` is `active` or `closed`. `closed_on` is a date for closed accounts.
- `consent` is `null` when consent was never asked.
