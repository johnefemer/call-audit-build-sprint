# Ops Team Draft

The Tarango Net ops team started this deployment on a test VM. They report that it "runs". See [../client-notes.md](../client-notes.md) for their notes.

| File | Content |
|---|---|
| `docker-compose.yml` | Model server, Prometheus and node exporter |
| `deploy.sh` | The deploy script they run by hand on the VM |
| `prometheus.yml` | Prometheus configuration |
| `alerts.yml` | Alert rules |
