# Set B: Face Enrolment, Recall and Verification

Tarango Net wants customers to prove who they are with their face before a high-risk account change: a change of account owner, a router sent to a new address, or a refund to a new mobile wallet. An agent starts the check from the web app. The customer takes part from a service centre webcam or from a phone.

Read [verification-policy.md](verification-policy.md) first. The client's IT team added [client-notes.md](client-notes.md), [customer records](data/) and a [prototype](prototype/). Like the Set A material, none of it has been checked. Report each issue you find.

## Parts

Parts 1 to 4 are the core. Finish them before part 5.

1. **Enrolment (core).** The web app captures photos from the webcam. Each capture passes quality checks before use: exactly one face, face size, sharpness, pose and lighting. A rejected capture tells the user what to fix. The system records consent, computes a face template with a pre-trained model and stores it against the customer ID.
2. **Recall (core).** A webcam photo is matched against every enrolled template (1:N). The result is the closest matches with their scores, or "not enrolled". Seed the gallery with at least 50 identities from a public face dataset whose licence allows this use, plus your own enrolments.
3. **Verification with identity check (core).** A customer claims an account. The flow checks liveness, compares the live face with the claimed account's template only (1:1), and checks the photo and number on an identity document against the customer record. The result is verified, not verified, or referred, each with reasons. Every attempt is logged without the image.
4. **Evaluation (core).** A labelled set of at least 200 genuine pairs and 2,000 impostor pairs from at least 50 identities, kept apart from the data you use to set the threshold. One command reports the false match rate, the false non-match rate, the chosen threshold and how it was set. A spoof test covers a printed photo, a photo on a phone screen and a replayed video.
5. **Operations.** Metrics for enrolments, verifications by result, liveness failures and latency. Deletion of one customer's biometric data on request, with a record that proves it.

## Stack

| Part | Requirement |
|---|---|
| Face service | Your Set A language: Rust, Go or Python. Model inference may run through ONNX Runtime or the model's own library. |
| Models | Pre-trained face detection and recognition models of your choice. State each model, its source and its licence in an ADR. |
| Web capture | The Set A web app, React and TypeScript |
| Storage | PostgreSQL for templates and attempts. No biometric data in ClickHouse. |
| Runtime | The Set A VM, on CPU |

## Operating Constraints

| Area | Constraint |
|---|---|
| Volume | 1,500 verifications a day, 200 in the peak hour. 20,000 enrolled customers in the first year. |
| Latency | A verification result within 3 seconds of capture at peak, on CPU. |
| Error rates | False match rate at most 1 in 10,000 at the chosen threshold. False non-match rate at most 3 in 100 on captures that pass the quality checks. |
| Spoofing | A printed photo, a photo on a screen and a replayed video are rejected. |
| Biometric data | Consent is recorded before enrolment. Templates are encrypted at rest. Raw photos are kept only as the policy allows. No face image or template reaches logs, metrics or ClickHouse. |
| Access | Only a supervisor enrols or deletes. An agent starts a verification. Every attempt is recorded. |

## Layout

```text
face/                face service in your Set A language
web/                 capture and verification screens, in the Set A web app
evals/face/          pair lists, spoof test, the evaluation command
docs/adrs/           at least one ADR each on the model, the threshold and liveness
```

## Deliverables

- Enrolment, recall and verification running on the live URL
- The evaluation report in the README: false match rate, false non-match rate, threshold, spoof test results, latency
- Issues found in the Set B material, in the submission note
- A Set B section in the submission note
