# Call Audit Build Sprint

Build an AI system that audits customer care calls for Tarango Net, a fictional broadband provider, and run it on a real server. One person builds alone, in a private copy of this repository, for a fixed window. Everyone delivers Set A, the call audit, plus one of two further sets: Set B, face verification, or Set C, self-hosted model operations. This repository holds the briefs, the client's material, the templates and the submission rules.

Do not fork this repository. Create a private copy from it as [SUBMISSION.md](docs/SUBMISSION.md) describes.

## Contents

| Path | Purpose |
|---|---|
| [docs/BRIEF.md](docs/BRIEF.md) | The task: scope, stack, language choice, operating constraints, method and deliverables |
| [docs/SUBMISSION.md](docs/SUBMISSION.md) | Your private copy, secrets, how to submit and the checklist |
| [docs/qa-policy.md](docs/qa-policy.md) | The quality checklist, policy versions, service policy and transcript format |
| [docs/client-notes.md](docs/client-notes.md) | Notes from the client's IT team |
| [data/](data/) | A call export from the client's call system and the client's labels for six calls |
| [prototype/](prototype/) | A script from the client's IT team |
| [sets/B/](sets/B/) | Set B: face enrolment, recall and verification. Brief, policy, client notes, customer records and a prototype |
| [sets/C/](sets/C/) | Set C: self-hosted 3B model operations. Brief, ops team notes and their draft deployment |
| [templates/](templates/) | Templates for the RFC, decision records, AI log and submission note |

## Status of the Material

Everything in `docs/client-notes.md`, `data/`, `prototype/` and the client notes, data, prototype and draft under `sets/` comes from the client as received. None of it has been checked. It may contain errors, gaps and statements that conflict with each other or with the brief.

Check the material before you rely on it. Report each issue you find in your submission note with the evidence and how you settled it: a question to the contact, or a stated assumption. Do not edit the provided files.

## Your Solution

Feel free to improvise. Within the stack and the operating constraints in the brief, the design is yours: architecture, libraries, data model, prompts, tests and tools. Choose the solution you are comfortable with and can defend. Explain it in your RFC and ADRs, and be ready to walk through it in the live session.

## Start Here

1. Read [docs/BRIEF.md](docs/BRIEF.md), the brief of the set you add ([Set B](sets/B/BRIEF.md) or [Set C](sets/C/BRIEF.md)), and [docs/SUBMISSION.md](docs/SUBMISSION.md).
2. Select **Use this template** and create a private repository under your own account.
3. Add the reviewer account `johnefemer` to your repository with read access.
4. Clone your repository and work on `main`.

## Rules in Short

- Work in your private copy. Do not fork this repository and do not publish your work.
- Submit by replying to your invitation with your repository link and final commit hash.
- No credentials, keys, tokens or server addresses in any commit.
- No real personal data.
- Questions go to the contact named in your invitation. Do not use public issues for questions about access or credentials.

The task content is provided for this build only.

## Run (Set A solution on this branch)

1. Copy `.env.example` to `.env` and fill the local database, Redis, and login passwords.
2. Start the API and the worker from the repository root:

```bash
cargo run -p api
cargo run -p worker
```

3. Start the web app:

```bash
cd web
npm install
npm run dev
```

Open the Vite URL and sign in with the supervisor or agent username and password. The API stores those users, their roles, and the static role permissions.

For Cloudflare Pages, run `npm run build` in `web/`. The output is `web/dist`. `web/public/_redirects` sends unknown paths to `index.html`. Set `VITE_API_BASE_URL` at build time to the public API URL. The Pages workflow runs only by hand.

## Evaluation

```bash
cargo run -p evals
```

The command prints agreement per checklist item and per verdict for the labelled set in `evals/calls.json`. Labels were written by hand against the policy before any model run. See `evals/LABELLING.md`.

When `LLM_API_KEY` is empty, the worker and this command use local rules. Cost per call is then 0. With a key, the worker calls the configured model.

## API docs

`GET /openapi.json` lists the public routes.

## Deploy

Backend files are in `infra/`. The brief's planned host is an Oracle Cloud Always Free VM with Cloudflare Pages for the web build. A free always-on VM was not available, so an interim Render Blueprint is in [`render.yaml`](render.yaml) (API, free worker as web, frontend) for the demo only; this is not the production deploy shape. Steps: [docs/RENDER_DEPLOY.md](docs/RENDER_DEPLOY.md). Workflows run only when started by hand. See also `infra/DEPLOY.md`.

## Known gaps

- Live Render deploy still needs Blueprint Apply. Prod should not stay on this Render layout.
- Model agreement and cost against a hosted model are not fully measured; evals score with local rules when no key is set.
