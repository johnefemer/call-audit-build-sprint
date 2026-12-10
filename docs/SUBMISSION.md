# Submission Guide

You work in your own private copy of this repository, under your own GitHub account. No one else sees your work until you share it with the reviewer account.

## Set Up

1. Open https://github.com/johnefemer/call-audit-build-sprint and select **Use this template**, then **Create a new repository**.
2. Choose your own account as the owner, name the repository `call-audit-build-sprint`, and set it to **Private**.
3. In your new repository, open **Settings**, **Collaborators**, and add the reviewer account `johnefemer` with read access.
4. Clone your repository and work on `main`.

```bash
git clone https://github.com/<your-account>/call-audit-build-sprint.git
cd call-audit-build-sprint
```

Create your copy on the first day. This repository stays public for a limited time only.

## Work Rules

- Commit in small steps with clear messages in this form: `type(scope): summary`. Example: `feat(worker): validate audit output against schema`.
- Push often. Your commit history is part of the review.
- Do not edit the provided files in `docs/`, `data/`, `prototype/`, `sets/` and `templates/`. The review reads them as given. Report problems in your submission note and handle them in your system. You may replace the root `README.md`.
- Keep your repository private. Do not publish it or a fork of it.

## Secrets and Deployment

- Deployment secrets go in your repository's Actions secrets. They never appear in a commit.
- Commit an `.env.example` with empty values. The `.gitignore` already excludes `.env` files.

## Submit

1. Push your final commit before the freeze time.
2. Reply to your invitation email with your repository link and the full hash of your final commit.

```bash
git rev-parse HEAD
```

3. Send the live URL and the two test logins in the same reply, not in the repository.

The commit you name is reviewed. Commits pushed after the freeze time are ignored. Do not rewrite history after you submit.

## Submission Checklist

- [ ] My repository is private and the reviewer account has access
- [ ] `SUBMISSION_NOTE.md` is at the root, from [templates/SUBMISSION_NOTE.md](../templates/SUBMISSION_NOTE.md), and names my role, Set A scope level, second set (B or C) and language
- [ ] `docs/ai-log.md` is current, from [templates/AI_LOG.md](../templates/AI_LOG.md)
- [ ] The RFC and at least three ADRs are in `docs/`, one of them on my language choice
- [ ] The API and the worker are in one language: Rust, Go or Python
- [ ] The pipeline runs the tests and the code checks for my language before it deploys
- [ ] The evaluation command runs and its result is in the README
- [ ] Issues found in the provided material, for Set A and my second set, are listed with evidence
- [ ] My second set's deliverables are in place, as its brief lists them
- [ ] The provided files are unchanged
- [ ] No credentials, keys, tokens or server addresses are in any commit
- [ ] My reply has the repository link, the final commit hash, the live URL and the test logins

## Data and Secrets Rules

- Never commit credentials, API keys, tokens, private keys, server addresses or private messages.
- Use only the fictional data provided or data you make up. No real customer, employee or personal data.
- If a secret is committed by mistake, tell the contact at once so that the key is rotated. Removing the commit is not enough.
