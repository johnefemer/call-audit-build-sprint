ALTER TABLE calls ADD COLUMN IF NOT EXISTS hold_reason TEXT;
ALTER TABLE calls ADD COLUMN IF NOT EXISTS review_reason TEXT;

ALTER TABLE calls DROP CONSTRAINT IF EXISTS calls_status_check;
ALTER TABLE calls ADD CONSTRAINT calls_status_check
    CHECK (status IN ('pending', 'processing', 'completed', 'human_review', 'failed', 'held'));

ALTER TABLE audits ADD COLUMN IF NOT EXISTS policy_version TEXT;
ALTER TABLE audits ADD COLUMN IF NOT EXISTS prompt_version TEXT;
ALTER TABLE audits ADD COLUMN IF NOT EXISTS prompt_tokens BIGINT;
ALTER TABLE audits ADD COLUMN IF NOT EXISTS completion_tokens BIGINT;

ALTER TABLE audits DROP CONSTRAINT IF EXISTS audits_pkey;
ALTER TABLE audits ADD COLUMN IF NOT EXISTS id BIGSERIAL;
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'audits_pkey'
    ) THEN
        ALTER TABLE audits ADD CONSTRAINT audits_pkey PRIMARY KEY (id);
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS audits_call_created_idx ON audits (call_id, created_at DESC);

CREATE OR REPLACE VIEW latest_audits AS
SELECT DISTINCT ON (call_id)
    id,
    call_id,
    result,
    model,
    latency_ms,
    cost_usd,
    policy_version,
    prompt_version,
    prompt_tokens,
    completion_tokens,
    created_at
FROM audits
ORDER BY call_id, created_at DESC, id DESC;
