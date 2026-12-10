ALTER TABLE audits ADD COLUMN model_version TEXT;

CREATE TABLE held_calls (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    call_id TEXT,
    reason TEXT NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX held_calls_created_at_idx ON held_calls (created_at);
