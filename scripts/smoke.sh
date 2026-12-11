#!/bin/sh
set -eu
base="${1:-http://127.0.0.1:8080}"
curl -fsS "$base/health" | grep -q '"status":"ok"'
echo "health ok"
