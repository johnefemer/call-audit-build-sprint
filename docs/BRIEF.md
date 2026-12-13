# Task Brief

## Sets

The task has three sets. You deliver Set A, plus one of Set B or Set C.

| Set | Task | Brief |
|---|---|---|
| A | Call Audit: an AI system that audits customer care calls. Everyone delivers it, at Core level or above. | This file |
| B | Face enrolment, recall and verification with an identity check, in the Set A system | [sets/B/BRIEF.md](../sets/B/BRIEF.md) |
| C | A self-hosted 3B parameter model on a VM, with automated deployment, monitoring and recovery | [sets/C/BRIEF.md](../sets/C/BRIEF.md) |

Pick B if your strength is computer vision or applied ML. Pick C if your strength is DevOps or ML operations. State your choice at kickoff and in your submission note.

## Format

- You work alone for a fixed window and deliver one deployed system from your own private copy of this repository: Set A plus your second set.
- The stack is fixed, except for one choice: write the API and the worker in Rust, Go or Python. Say at kickoff which language you chose and if you have used any part of the stack in production.
- AI coding tools are expected for all work. How you direct and check them is part of the review.
- The client's material in this repository is unverified. Check it before you rely on it, and report each issue you find. See [Status of the Material](../README.md#status-of-the-material).
- Plan for about 24 hours of work: about 14 for Set A at Core level and about 10 for your second set. The scope is tight. Record anything you cut in a known gaps list.
- The window ends with a two-hour live session: a walk through the running system, a change to your own code, a fault drill and a design extension.

## Schedule

| Step | When | Content |
|---|---|---|
| Kickoff call | Day 0 | 30 minutes. Brief, access and questions. |
| Build window | Day 0 to Day 3 | Code freeze at the end. Later commits are not reviewed. |
| Live session | Day 4 | Two hours. |

Dates and times are in your invitation.

## System Scope

The system is Call Audit for Tarango Net, a fictional broadband provider. Supervisors listen to a small sample of customer care calls today. They want every call transcript audited against a quality checklist. The checklist, the service policy and the transcript format are in [qa-policy.md](qa-policy.md). The client's IT team added [client-notes.md](client-notes.md), a call export, labels for six calls and a [prototype](../prototype/).

Set A has seven parts. Parts 1, 2 and 5 are the core. Finish them before the rest.

Choose the scope level that fits your role and experience, and state it in your submission note. Your work is reviewed against the level you choose.

| Level | Parts |
|---|---|
| Core | 1, 2 and 5, deployed and running |
| Standard | Core, plus 3, 4 and 6 |
| Full | All seven parts |

1. **Ingestion (core).** Transcripts are uploaded through the API and the web app. Each record is validated before use. A record that cannot be processed is held with a reason and the rest of the file is processed. Uploading the same data again changes no result.
2. **Audit (core).** A background worker judges each call against the six checklist items under the policy version of its business day. Each item gets a verdict, the evidence turn numbers and a one-sentence reason. Output is validated against a schema and the evidence is checked against the transcript. A call that cannot be judged reliably goes to human review with a reason. No call is passed by default.
3. **Analytics.** Results are stored in ClickHouse. The dashboard shows pass rate by checklist item, by agent and by business day, and the call score as defined in the policy.
4. **Web app.** Call list, call detail with verdicts and highlighted evidence, the review queue and the dashboard. Login with two roles: a supervisor sees all calls, an agent sees own calls only.
5. **Evaluation (core).** A labelled set of at least 30 calls that you create, and one command that runs the audit over it and reports agreement per checklist item and per verdict. State how the set was made and labelled, and how you checked the labels.
6. **Deployment.** The system runs on the provided server and hostnames over HTTPS. A pipeline deploys it from your repository.
7. **Operations.** Structured logs, a health endpoint, metrics for calls processed, calls held, calls in review, failures, model latency, tokens and cost per call, and a one-page runbook.

Optional: a question box that answers from audit data with references, audio upload with speech to text.

## Stack

| Part | Requirement |
|---|---|
| API and worker | Your choice of Rust, Go or Python, one language for both. For example Rust with axum and tokio, Go with net/http or chi, Python with FastAPI. |
| Code checks | Rust: clippy and tests. Go: go vet and tests. Python: type hints checked by mypy or pyright, and tests. Dependencies pinned with a lock file. |
| Analytics store | ClickHouse |
| Transactional store | PostgreSQL |
| Queue | RabbitMQ or Redis Streams |
| Web app | React and TypeScript on Cloudflare Pages |
| Runtime | Docker Compose on one Linux VM, nginx in front, Cloudflare proxy |
| Pipeline | GitHub Actions |
| Model access | One API key with a spending cap. The model choice is yours and must be justified. |

## Operating Constraints

Design for these figures. Show the calculation in your RFC and the measured figures in your README.

| Area | Constraint |
|---|---|
| Volume | 9,000 calls a day, 1,100 in the peak hour. |
| Call size | Median call about 1,300 tokens. One call in a hundred is above 9,000 tokens. |
| Latency | An audit result within 10 minutes of upload at peak. |
| Model limits | The key allows 60 requests and 90,000 tokens a minute, and 8,000 tokens per request. |
| Cost | 3,000 model tokens per call on average, input and output together. |
| Outage | A model outage of up to two hours is tolerated. Uploads continue, calls wait, and no call is audited twice. |
| Server | One VM with 4 vCPU and 8 GB of memory runs everything except the web app. |
| Personal data | Personal data never leaves the server and never reaches logs, metrics or ClickHouse. |
| Access | The API enforces roles on every request. TLS on every hop. |
| Time | Business days are in Asia/Dhaka. |
| Traceability | Every audit records the policy version, the prompt version and the model version. A re-audit keeps earlier results. |

## Method

- Write a short RFC before the first code. Write a decision record (ADR) for each significant decision, at least three. One ADR records your language choice for the API and worker, and why.
- Keep the instruction file for your AI tool (`AGENTS.md` or equivalent) in the repository.
- Keep an AI log: the tools used, the prompts or session exports that mattered, and what you rejected or rewrote and why.
- Tests and the evaluation command are the checks on generated code. State what each one covers.
- Questions go to the contact named in your invitation, who answers as the client would. Record each answer you rely on. Assumptions made without asking go into the RFC.

## Layout of Your Repository

Keep the provided files as they are. Add your system next to them.

```text
README.md            may be replaced: run instructions, evaluation report, measured figures, known gaps
SUBMISSION_NOTE.md   from templates/SUBMISSION_NOTE.md
AGENTS.md            instructions for your AI coding tool
docs/
  rfcs/              design before code
  adrs/              one file per decision
  ai-log.md          from templates/AI_LOG.md
  runbook.md
api/                 API service in your chosen language
worker/              audit worker in the same language
web/                 React and TypeScript web app
infra/               Docker Compose, nginx, deployment configuration
evals/               labelled set and the evaluation command
face/ or model-host/ your second set, as its brief describes
```

## Access Provided

- One Linux VM with SSH access, two hostnames, a Cloudflare Pages project and a model API key.
- Access details arrive privately. None of them belong in this repository. Secrets go in your repository's Actions secrets. See [SUBMISSION.md](SUBMISSION.md).
- You use your own AI coding tools. Say at kickoff which ones.

## Deliverables at Code Freeze

- Live URL and two test logins, one per role, sent to the contact
- The system in your repository, with the layout above
- Evaluation report in the README: agreement per item and per verdict, model used, tokens and cost per call
- Issues found in the provided material, with evidence and how each was settled
- Known gaps list
- Submission note, with your role, Set A scope level, second set and language

## Review Basis

Each set is reviewed against its own brief. The review covers six areas: design against the operating constraints, audit quality and how it is measured, handling of the client's material, AI-assisted method, delivery and operations, and the live session. A small system that is deployed, tested and understood is rated above a larger one that is not. Rust, Go and Python are reviewed to the same standard. The language choice earns no points of its own.
