# ADR 0004: Review rule

- Status: accepted
- Deciders: b001
- Date: 2026-12-11

## Context

A model answer can be invalid. Guessing a pass would hide that.

## Options

- Store the model answer as given.
- Validate, retry once, then mark `needs_review`.

## Decision

Validate the result against the transcript. If a model answer fails, retry once with the errors. If it still fails, or the model call fails, mark the audit `needs_review`.

## Consequences

Some calls wait for a person. The stored result is not filled in by default.
