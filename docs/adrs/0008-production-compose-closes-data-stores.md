# ADR 0008: Production Compose does not publish the data stores

- Status: accepted
- Deciders: yousuf-001
- Date: 2026-12-14

## Context

The review found default passwords, published data-store ports, a pre-filled login form, and no live deploy. The brief requires TLS on every hop. Client note 11, which says plain HTTP from Cloudflare to the server is fine, is rejected in the submission note. The VM runs Postgres, ClickHouse, RabbitMQ, the API, the worker, and nginx. The web app is on Cloudflare Pages.

## Options

- Keep the current Compose file, with Postgres, ClickHouse, RabbitMQ, and the API published, for both the laptop and the VM.
- Publish the data stores on `127.0.0.1` only, including on the VM.
- Publish only nginx on the VM. Bind the data stores to localhost in a separate dev file.

## Decision

The production Compose file publishes nginx only. Postgres, ClickHouse, RabbitMQ, and the API stay on the Docker network. A dev override binds the data-store ports to `127.0.0.1` for local `cargo run`.

Passwords and `JWT_SECRET` come from the environment. There is no default password in the production file. When `APP_ENV=production`, the API refuses to start if `JWT_SECRET` is missing or is still `change-me-in-real-deploy`, or if a seed password is missing or is `supervisor` or `agent`.

The login form starts with an empty username and password.

nginx serves TLS. Certificate files are mounted at runtime and are not committed. Port 80 redirects to HTTPS. The documented Cloudflare mode is Full (strict). The deploy workflow reads hostnames and keys from Actions secrets. It does not deploy when those secrets are absent, and it does not write them into the repository.

## Consequences

- A laptop that runs the API on the host needs the dev override.
- A production boot with the example secrets fails closed.
- Implemented. The production Compose file publishes nginx on 80 and 443 only. The dev file binds the data stores to 127.0.0.1 and serves HTTP on 127.0.0.1:8080. The API refuses the example JWT and the example seed passwords when `APP_ENV=production`. The login form starts empty. Certificate files are mounted and not committed. The deploy workflow does not deploy when the Actions secrets are absent.
