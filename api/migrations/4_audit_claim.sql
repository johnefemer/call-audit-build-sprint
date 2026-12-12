ALTER TABLE audits ADD COLUMN claimed_at TIMESTAMPTZ;

CREATE UNIQUE INDEX audits_call_id_uidx ON audits (call_id);
