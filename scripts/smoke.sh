#!/bin/sh
set -eu
base="${1:-http://127.0.0.1:8080}"
curl -fsS "$base/health" | grep -q '"status":"ok"'

if [ -n "${API_TOKEN_SUPERVISOR:-}" ]; then
  call_id="SMOKE-$(date +%s)"
  body=$(printf '{"call_id":"%s","agent_id":"A-01","agent_name":"Farhana","started_at":"2026-11-20T09:05:00+06:00","language":"en","turns":[{"n":1,"speaker":"agent","text":"Thank you for calling Tarango Net. This is Farhana."},{"n":2,"speaker":"customer","text":"My internet is down."}]}' "$call_id")
  first=$(curl -fsS -H "Authorization: Bearer $API_TOKEN_SUPERVISOR" -H "Content-Type: application/json" -d "$body" "$base/calls")
  echo "$first" | grep -q '"audit_id"'
  second=$(curl -fsS -H "Authorization: Bearer $API_TOKEN_SUPERVISOR" -H "Content-Type: application/json" -d "$body" "$base/calls")
  echo "$second" | grep -q '"status":"duplicate"'
  first_id=$(echo "$first" | sed -n 's/.*"audit_id":"\([^"]*\)".*/\1/p')
  second_id=$(echo "$second" | sed -n 's/.*"audit_id":"\([^"]*\)".*/\1/p')
  [ -n "$first_id" ] && [ "$first_id" = "$second_id" ]
fi

echo "smoke ok"
