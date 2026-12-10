//! Shared types, schema and validation for the call-audit system.

pub mod transcript;

pub use transcript::{parse_call, parse_calls, Call, Language, Speaker, Turn};
