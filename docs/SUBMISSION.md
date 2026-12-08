# Submission Guide

## Branch Model

| Branch | Owner | Use |
|---|---|---|
| `main` | Hiring team | Task brief and data. Read only. |
| `integration` | Both engineers | The shared system. Changes arrive by pull request only. |
| `engineer-a` | First engineer | Personal branch: daily work and the individual submission |
| `engineer-b` | Second engineer | Personal branch: daily work and the individual submission |

Your branch code is in your invitation. Names of people are not used in this repository: not in branch names, file names, documents or commit messages. Where a document asks who did something, write the branch code.

## Work on Your Own Branch

1. Clone the repository and switch to your branch.

```bash
git clone https://github.com/johnefemer/call-audit-build-sprint.git
cd call-audit-build-sprint
git switch engineer-a        # use your own branch code
```

2. Commit in small steps with clear messages in this form: `type(scope): summary`. Example: `feat(worker): validate audit output against schema`.
3. Push only to your own branch, or to short-lived branches under your code.

```bash
git push origin engineer-a
git switch -c engineer-a/audit-worker
git push origin engineer-a/audit-worker
```

4. Keep your branch current with the shared branch.

```bash
git fetch origin
git merge origin/integration
```

5. Never force-push to `integration`. Never push to `main` or to your teammate's branch.

## Pull Requests into Integration

- Open a pull request from your branch, or from a branch under your code, into `integration`.
- Your teammate reviews it. One approval is required before merge.
- Fill in the pull request template. Keep each pull request small, under about 400 changed lines where possible.
- Do not approve or merge your own pull request without the review.
- Review your teammate's pull requests within half a working day. A review has comments on correctness, security and readability, not only an approval.
- Once the pipeline exists, it must pass before merge.

## Individual Submission on the Personal Branch

At code freeze your personal branch must contain these items.

1. `SUBMISSION_NOTE.md` at the root of the branch, written from [templates/SUBMISSION_NOTE.md](../templates/SUBMISSION_NOTE.md).
2. `docs/ai-log/<branch-code>.md`, written from [templates/AI_LOG.md](../templates/AI_LOG.md).
3. All of your work. Anything not merged into `integration` is listed in the note with the reason.
4. The latest state of `integration` merged in, so that the branch builds and runs.

## Team Submission on Integration

At code freeze the `integration` branch must contain these items.

1. The system as deployed, in the layout given in the [brief](BRIEF.md#repository-layout-on-integration).
2. `README.md` with the ownership table by branch code, run instructions, the evaluation report and the known gaps list.
3. `docs/rfcs/` with the RFC written before the first code, and `docs/adrs/` with at least three decision records.
4. `AGENTS.md`, `CHANGELOG.md`, `docs/runbook.md` and both AI logs.
5. `evals/` with the labelled set and the evaluation command.

## Code Freeze

- The freeze time is in your invitation.
- The last commit before the freeze time on `integration` and on each personal branch is assessed. Later commits are ignored.
- Do not rewrite history on any branch after the freeze.
- Send the live URL and the two test logins in the team channel, not in the repository.

## Submission Checklist

- [ ] `SUBMISSION_NOTE.md` is at the root of my branch
- [ ] My AI log is at `docs/ai-log/<branch-code>.md`
- [ ] My work is merged into `integration`, or listed as unmerged with the reason
- [ ] `integration` is merged into my branch and the system builds from it
- [ ] The evaluation command runs and its result is in the README
- [ ] No credentials, keys, tokens or server addresses are in any commit
- [ ] No names of people are in any file, branch name or commit message
- [ ] The live URL and test logins are sent in the team channel

## Public Repository Rules

This repository is public. Everything pushed to it can be read by anyone.

- Never commit credentials, API keys, tokens, private keys, server addresses or private messages.
- Keep configuration in environment variables and in repository secrets. Commit an `.env.example` with empty values. The `.gitignore` on `main` already excludes `.env` files.
- Use only fictional data. No real customer, employee or personal data.
- Use branch codes in place of names.
- If a secret is committed by mistake, tell the hiring contact at once so that the key is rotated. Removing the commit is not enough.
