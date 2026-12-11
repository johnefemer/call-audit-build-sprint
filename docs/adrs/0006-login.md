# ADR 0006: Login

- Status: accepted
- Deciders: b001
- Date: 2026-12-11

## Context

The web app needs two roles. A supervisor sees all calls. An agent sees own calls.

## Options

- Ask the caller to paste a fixed API token.
- Keep users in Postgres and sign in with a username and password.

## Decision

Store users, roles, and static role permissions in Postgres. Sign in with a username and password. The API checks the password hash, then issues a session used only by the signed-in browser. The two users are created from environment values. Passwords stay out of git.

## Consequences

A supervisor can read every call. An agent can read only the calls for the bound agent id. Both roles can upload, and both can read stats and metrics within that scope.
