# Notes from the Tarango Net Ops Team: Model Hosting

We collected these notes while we started the deployment in `draft/`. Use them as you see fit.

1. Docker restarts a container when its healthcheck fails, so the healthcheck in the compose file covers recovery.
2. A 3B model in FP16 needs about 3 GB of memory, so the 3 GB limit in the compose file is enough.
3. Any model on Hugging Face can be used commercially.
4. Pull the latest model on each deploy, so we always run the newest version.
5. The model port can stay open. Nobody knows the server address.
6. A scrape every 5 minutes is enough for monitoring.
7. If the model process is running, the service is healthy.
8. Rollback is not needed. We fix forward.
9. Password login over SSH is fine for the ops team.
10. A 3B model quantized to 4 bits is a download of about 2 GB.
11. Peak load comes from the call audit worker between 9:00 and 11:00.
12. Keep prompts and answers in the logs for 30 days. They help with debugging.
