# Prototype

`audit_prototype.py` is a script from the Tarango Net IT team. They wrote it to try the idea of an automatic call audit before this build. See note 16 in [docs/client-notes.md](../docs/client-notes.md) for what the team says about it.

It is a Python script. It reads the call export, sends each call to a model and writes one row per checklist item to a ClickHouse table named `audits`.

```bash
pip install requests
MODEL_URL=... MODEL_KEY=... CLICKHOUSE_URL=... python audit_prototype.py ../data/calls-export.json
```

The table it expects:

```sql
CREATE TABLE audits (
  call_id String,
  agent String,
  day Date,
  item String,
  verdict String,
  reason String,
  score Float64
) ENGINE = MergeTree ORDER BY (day, call_id, item);
```
