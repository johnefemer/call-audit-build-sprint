//! Redis Stream names shared by the API publisher and the worker.

pub const AUDIT_JOBS_STREAM: &str = "call_audit:audit.jobs";
pub const AUDIT_JOBS_GROUP: &str = "workers";

/// Approximate max length for the jobs stream. Older entries are trimmed.
pub const AUDIT_JOBS_MAXLEN: usize = 10_000;
