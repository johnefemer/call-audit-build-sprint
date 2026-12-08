# Task Brief

## Purpose and Format

- You work as one team of two for a fixed window and deliver one deployed AI system.
- The stack is fixed and is chosen to be new to you. Say so at kickoff if you have used any part of it in production.
- AI coding tools are expected for all work. The way you direct and check them is part of the assessment.
- The window ends with a two-hour live session. In that session each of you changes code the other wrote.
- Plan for about 14 hours of work each. The scope is tight. Record anything you cut in a known gaps list.

## Schedule

| Step | When | Content |
|---|---|---|
| Kickoff call | Day 0, evening | 30 minutes. Brief, access and questions. |
| Build window | Day 0 to Day 3, 6:00 pm | Code freeze at the end. Later commits are not assessed. |
| Daily note | Each evening | Five lines each in the team channel. See [templates/DAILY_NOTE.md](../templates/DAILY_NOTE.md). |
| Live session | Day 4 | Two hours. Demo, design questions, live change, incident drill. |

Dates and times are in your invitation.

## System Scope

The system is Call Audit for Tarango Net, a fictional broadband provider. Supervisors listen to a small sample of customer care calls today. They want every call transcript audited against a quality checklist. The checklist, the service policy and the transcript format are in [qa-policy.md](qa-policy.md). All data is fictional.

The team must deliver these seven parts.

1. **Ingestion.** Transcripts are uploaded through the API and the web app. A repeated upload of the same call does not create a second audit.
2. **Audit.** A background worker scores each call against the six checklist items. Each item gets a verdict, the evidence turn numbers and a one-sentence reason. The output is validated against a schema. A call that cannot be scored reliably is marked for human review.
3. **Analytics.** Results are stored for analysis. The dashboard shows pass rate by checklist item, by agent and by day.
4. **Web app.** Call list, call detail with verdicts and highlighted evidence, and the dashboard. Login with two roles: a supervisor sees all calls, an agent sees own calls.
5. **Evaluation.** A labelled set of at least 30 calls that you create, and one command that runs the audit over it and reports agreement per checklist item. State how the set was made and labelled.
6. **Deployment.** The system runs on the provided server and hostnames over HTTPS. A pipeline deploys it from the repository.
7. **Operations.** Structured logs, a health endpoint, metrics for calls processed, failures, model latency and cost per call, and a one-page runbook.

Optional: Bangla and mixed-language calls, a question box that answers from audit data with references, audio upload with speech to text.

## Fixed Stack

| Part | Requirement |
|---|---|
| API and worker | Rust (axum and tokio, or equivalent) |
| Analytics store | ClickHouse |
| Transactional store | PostgreSQL |
| Queue | RabbitMQ or Redis Streams |
| Web app | React and TypeScript on Cloudflare Pages |
| Runtime | Docker Compose on one Linux VM, nginx in front, Cloudflare proxy |
| Pipeline | GitHub Actions |
| Model access | API key with a spending cap. The model choice is yours and must be justified. |

## Team Rules

- The shared system lives on the `integration` branch of this repository. Every change arrives there through a pull request reviewed by the other engineer.
- Each engineer has a personal branch. The branch model and the submission rules are in [SUBMISSION.md](SUBMISSION.md).
- Split ownership in the first hour and record it in the README on `integration`. Each of you owns one Rust service: the API or the worker.
- Questions go to the team channel. The contact there answers as the client would. Assumptions made without asking go into the RFC.
- This repository is public. No secrets and no real personal data anywhere.

## AI-Assisted Method

- Write a short RFC before the first code. Write a decision record (ADR) for each significant decision, at least three.
- Keep the instruction file for your AI tool (`AGENTS.md` or equivalent) in the repository.
- Keep an AI log: the tools used, the prompts or session exports that mattered, and what you rejected or rewrote and why.
- Tests and the evaluation command are the checks on generated code. State what each one covers.

## Repository Layout on Integration

Documents sit at the root. Each app has its own directory with its code.

```text
README.md            ownership table, run instructions, evaluation report, known gaps
AGENTS.md            instructions for the AI coding tool
CHANGELOG.md
docs/
  rfcs/              design before code
  adrs/              one file per decision
  memory/            working context kept for people and AI tools
  ai-log/            one file per engineer, named by branch code
  runbook.md
api/                 Rust API service
worker/              Rust audit worker
web/                 React and TypeScript web app
infra/               Docker Compose, nginx, deployment configuration
evals/               labelled set and the evaluation command
```

## Access Provided

- Write access to this repository, one Linux VM with SSH access for both engineers, two hostnames, a Cloudflare Pages project, a model API key and the team channel.
- Access details arrive privately. None of them belong in this repository.
- You use your own AI coding tools. Say at kickoff which ones.

## Deliverables at Code Freeze

- Live URL and two test logins, one per role, sent in the team channel
- The system on `integration`, with the layout above
- Evaluation report in the README: agreement per item, model used, cost per call
- Known gaps list
- One submission note per engineer on the personal branch

## Assessment Basis

Each engineer is assessed individually on six areas: learning of the new stack, AI system quality, AI-assisted method, delivery and deployment, teamwork, and live problem solving. A small system that is deployed, tested and understood is rated above a larger one that is not.
