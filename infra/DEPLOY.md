# Deploy notes

Backend runs on one Oracle Cloud Always Free VM. Frontend runs on Cloudflare Pages.

No address, password, or key belongs in this file.

1. Build the api and worker images for the VM architecture.
2. Copy compose files and nginx config to the VM. Keep `.env` on the server only. Set `LLM_API_KEY`, `LLM_MODEL`, and `LLM_BASE_URL` there for OpenRouter. Set `AUTH_SUPERVISOR_PASSWORD` and `AUTH_AGENT_PASSWORD` so the two login users can be created.
3. Place the origin certificate in `infra/certs` on the server.
4. Start Postgres and Redis, then api, worker, and nginx.
5. Check `GET /health` over HTTPS.
6. Set the Pages API URL, build `web/`, and deploy to Cloudflare Pages.
7. Set `WEB_ORIGIN` to the Pages origin and restart the API.

If health fails after a deploy, start the previous image tag and check health again.

Workflows run only when started by hand.
