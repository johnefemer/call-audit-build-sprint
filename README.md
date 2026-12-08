# Call Audit Build Sprint

A hands-on engineering assessment. Two engineers work as one team for a fixed window and deliver one deployed AI system. This repository holds the task, the data and the submission rules.

This repository is public. Read the [public repository rules](docs/SUBMISSION.md#public-repository-rules) before your first commit.

## Contents

| Path | Purpose |
|---|---|
| [docs/BRIEF.md](docs/BRIEF.md) | The task: scope, fixed stack, team rules and deliverables |
| [docs/SUBMISSION.md](docs/SUBMISSION.md) | Branches, pull requests and what each engineer submits on a personal branch |
| [docs/qa-policy.md](docs/qa-policy.md) | The quality checklist, the service policy and the transcript format |
| [data/sample-calls.json](data/sample-calls.json) | Three sample calls with labels. They show the format. They are not an evaluation set. |
| [templates/](templates/) | Templates for the RFC, decision records, AI log, daily note and submission note |

## Start Here

1. Read [docs/BRIEF.md](docs/BRIEF.md) and [docs/SUBMISSION.md](docs/SUBMISSION.md).
2. Find your branch code in your invitation. It is `engineer-a` or `engineer-b`.
3. Clone the repository and switch to your branch.

```bash
git clone https://github.com/johnefemer/call-audit-build-sprint.git
cd call-audit-build-sprint
git switch engineer-a        # use your own branch code
```

4. Agree the split of work with your teammate in the first hour and record it on the `integration` branch.

## Branches

| Branch | Use |
|---|---|
| `main` | Task brief and data. Read only. |
| `integration` | The shared system. Changes arrive by pull request only. |
| `engineer-a` | Personal branch of the first engineer |
| `engineer-b` | Personal branch of the second engineer |

## Rules in Short

- Do not push to `main`.
- Do not push directly to `integration`. Open a pull request and have your teammate review it.
- Push only to your own branch, or to short-lived branches under your code such as `engineer-a/audit-worker`.
- No credentials, keys, tokens or server addresses in any commit.
- No real personal data. No names of people. Use branch codes.

## Questions

Ask in the team channel named in your invitation. Do not use public issues for questions about access or credentials.

The task content is provided for this assessment only.
