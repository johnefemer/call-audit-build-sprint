# Set C: Self-Hosted 3B Model with Automated Operations

Tarango Net wants call transcripts to stay on servers it controls. It plans to run its own language model for the call audit instead of a hosted API. Your job is the operations side: host a 3B parameter model on a VM through a fully automated process, watch it, and bring it back on its own when it fails.

The client's ops team started a deployment. Their files are in [draft/](draft/) and their notes in [client-notes.md](client-notes.md). Like the Set A material, none of it has been checked. Report each issue you find.

## Parts

Parts 1 to 5 are the core. Finish them before parts 6 and 7.

1. **Provisioning (core).** One command or one pipeline run builds the VM from nothing: users, SSH keys, firewall, packages, the container runtime and the model server. Use infrastructure as code (Terraform, Ansible, cloud-init or equivalent). The only manual step is adding secrets.
2. **Model serving (core).** An instruction-tuned model of about 3 billion parameters (2.5 to 4 billion), served behind an OpenAI-compatible API that requires a key, through nginx with TLS. The weights are fetched by a pinned revision and checked against a hash.
3. **Deployment pipeline (core).** GitHub Actions deploys on every push to `main`: checks, deploy, smoke test. A release that fails its smoke test is rolled back to the last good release without a person.
4. **Monitoring and alerting (core).** Metrics for requests, errors, latency (p50 and p95), time to first token, tokens per second, CPU, memory, disk, and GPU when there is one. A dashboard. Alerts for service down, slow answers, memory pressure and disk space, delivered to a channel you name.
5. **Failure recovery (core).** The service comes back on its own after a crash, after a failed health check and when the process runs but stops answering. Repeated failures of a new release restore the previous release. Every recovery is logged and alerted. A fault drill script triggers each case.
6. **Load test.** One command runs the load in the constraints and reports the measured figures.
7. **Runbook.** One page: how to deploy, roll back, rotate the key, read the dashboard and handle each alert.

## Stack

| Part | Requirement |
|---|---|
| Model server | Your choice, for example llama.cpp server, Ollama behind a gateway, vLLM or TGI. Justify it in an ADR. |
| Model | Your choice of an instruction-tuned model of about 3B parameters. State its licence and why it allows the client's commercial use. |
| Provisioning | Terraform, Ansible, cloud-init or equivalent |
| Runtime | Docker Compose or systemd on one Linux VM, nginx in front, Cloudflare proxy |
| Monitoring | Prometheus and Grafana, or equivalent |
| Pipeline | GitHub Actions |

## Server

You choose the server: CPU or GPU, vCPU, memory and disk. Size it in your RFC from the model, the precision and the load below, with the monthly cost. Send the size you need to the contact within the first four hours. It is provided within the monthly cost cap in your invitation.

## Operating Constraints

| Area | Constraint |
|---|---|
| Load | 20 requests a minute sustained. Bursts of 60 a minute for 5 minutes, from the call audit worker. |
| Request size | Prompts of about 1,500 tokens, answers of about 300 tokens. |
| Latency | First token within 2 seconds at sustained load. A full answer within 30 seconds at the 95th percentile. |
| Recovery | Back in service within 2 minutes of a crash or a hang, without a person. A failed release rolled back within 5 minutes. |
| Security | The API never answers without a key. The model port is not reachable from the internet. SSH by key only. Secrets live in Actions secrets. TLS on every hop. |
| Data | Prompts and answers never reach logs or metrics. |

## Layout

```text
model-host/
  infra/             provisioning code
  deploy/            compose or systemd files, nginx, the deploy and rollback scripts
  monitoring/        Prometheus, alert rules, dashboards
  drills/            the fault drill script
  load/              the load test command
docs/adrs/           at least one ADR each on the model, the server size and the recovery design
docs/runbook.md
```

## Deliverables

- The model API live on its hostname, with a test key sent to the contact
- The dashboard URL and a read-only login sent to the contact
- Load test figures and fault drill results in the README
- Issues found in the Set C material, in the submission note
- A Set C section in the submission note
