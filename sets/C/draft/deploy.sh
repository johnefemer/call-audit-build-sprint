#!/bin/bash
# Deploy the model server. Run as root on the VM.

cd /opt/model-host

curl -fsSL https://ollama.com/install.sh | sh

export MODEL_API_KEY=tn-model-key-7f3a9c2e41

git pull
docker compose down
docker compose pull
docker compose up -d
docker compose exec model ollama pull llama3.2:3b

echo "Deployed"
