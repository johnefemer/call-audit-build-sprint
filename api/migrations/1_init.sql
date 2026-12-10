CREATE TABLE calls (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    call_id TEXT NOT NULL UNIQUE,
    content_hash TEXT NOT NULL,
    agent_id TEXT NOT NULL,
    started_at TIMESTAMPTZ NOT NULL,
    language TEXT NOT NULL,
    transcript JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE audits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    call_id TEXT NOT NULL REFERENCES calls (call_id),
    status TEXT NOT NULL,
    model TEXT,
    prompt_version TEXT,
    policy_version TEXT,
    latency_ms BIGINT,
    tokens_in BIGINT,
    tokens_out BIGINT,
    cost_usd DOUBLE PRECISION,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX audits_status_idx ON audits (status);

CREATE TABLE audit_items (
    audit_id UUID NOT NULL REFERENCES audits (id) ON DELETE CASCADE,
    item TEXT NOT NULL,
    verdict TEXT NOT NULL,
    evidence INTEGER[] NOT NULL DEFAULT '{}',
    reason TEXT NOT NULL,
    PRIMARY KEY (audit_id, item)
);
