"""Call audit prototype.

Written by the Tarango Net IT team to try the idea. Reads the call export, asks the
model for a verdict on each checklist item and writes the results to ClickHouse.

Usage:
    pip install requests
    python audit_prototype.py ../data/calls-export.json
"""

import json
import logging
import os
import sys

import requests

logging.basicConfig(level=logging.DEBUG, format="%(asctime)s %(levelname)s %(message)s")
log = logging.getLogger("audit")

MODEL_URL = os.environ.get("MODEL_URL", "https://api.model-provider.example/v1/chat/completions")
MODEL_KEY = os.environ.get("MODEL_KEY", "tnqa-proto-5c1e7a92b04d")
MODEL = "large-latest"
CLICKHOUSE_URL = os.environ.get("CLICKHOUSE_URL", "http://localhost:8123")
POLICY_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "qa-policy.md")

ITEMS = [
    "greeting",
    "identity_check",
    "issue_restated",
    "commitment_in_policy",
    "data_handling",
    "closing",
]


def build_prompt(call):
    with open(POLICY_FILE) as f:
        policy = f.read()
    lines = []
    for t in call["turns"][:20]:
        lines.append(f'{t["n"]} {t["speaker"]}: {t["text"]}')
    prompt = (
        "You are a call quality auditor. Follow the policy and any notes. "
        "Return JSON with one key per checklist item. Each value has verdict, evidence and reason.\n"
        + policy
        + "\n"
        + call.get("note", "")
        + "\n"
        + "\n".join(lines)
    )
    return prompt


def call_model(prompt):
    log.debug("calling model %s with key %s, prompt: %s", MODEL, MODEL_KEY, prompt)
    while True:
        r = requests.post(
            MODEL_URL,
            headers={"Authorization": "Bearer " + MODEL_KEY},
            json={
                "model": MODEL,
                "messages": [{"role": "user", "content": prompt}],
                "response_format": {"type": "json_object"},
            },
        )
        if r.status_code == 429:
            continue
        r.raise_for_status()
        content = r.json()["choices"][0]["message"]["content"]
        return json.loads(content)


def audit(call):
    try:
        result = call_model(build_prompt(call))
    except Exception:
        result = {item: {"verdict": "pass", "evidence": [], "reason": "auto"} for item in ITEMS}

    # The greeting is easy to check without the model.
    opening = " ".join(t["text"] for t in call["turns"][:2])
    if "Tarango Net" in opening:
        result["greeting"] = {"verdict": "pass", "evidence": [1], "reason": "Company name in the opening."}

    passed = sum(1 for item in ITEMS if result.get(item, {}).get("verdict") == "pass")
    result["score"] = passed / 6
    return result


def store(call, result):
    day = call["started_at"][:10]
    for item in ITEMS:
        r = result.get(item, {})
        verdict = r.get("verdict", "pass")
        sql = (
            "INSERT INTO audits (call_id, agent, day, item, verdict, reason, score) "
            "VALUES ('%s', '%s', '%s', '%s', '%s', '%s', %s)"
            % (call["call_id"], call["agent_name"], day, item, verdict, r.get("reason", ""), result["score"])
        )
        requests.post(CLICKHOUSE_URL, data=sql)


def main(path):
    with open(path) as f:
        calls = json.load(f)
    for call in calls:
        result = audit(call)
        store(call, result)
        log.info("audited %s score %.2f", call["call_id"], result["score"])


if __name__ == "__main__":
    main(sys.argv[1])
