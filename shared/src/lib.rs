//! Shared types, schema and validation for the call-audit system.

pub mod transcript;
pub mod validate_transcript;

pub use transcript::{parse_call, parse_calls, Call, Language, Speaker, Turn};
pub use validate_transcript::{validate_call, FieldError, MAX_TURNS};
