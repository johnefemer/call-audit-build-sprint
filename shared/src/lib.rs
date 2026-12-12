//! Shared types, schema and validation for the call-audit system.

pub mod audit;
pub mod content_hash;
pub mod policy;
pub mod queue;
pub mod transcript;
pub mod validate_audit;
pub mod validate_transcript;

pub use audit::{audit_result_json_schema, AuditResult, ChecklistItem, ItemResult, Verdict};
pub use content_hash::content_hash;
pub use policy::{call_score, policy_version_for, technician_visit_hours};
pub use queue::{AUDIT_JOBS_GROUP, AUDIT_JOBS_MAXLEN, AUDIT_JOBS_STREAM};
pub use transcript::{parse_call, parse_calls, Call, Language, Speaker, Turn};
pub use validate_audit::validate_audit_result;
pub use validate_transcript::{validate_call, FieldError, MAX_TURNS};
