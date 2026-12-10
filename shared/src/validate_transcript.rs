use crate::transcript::Call;
use thiserror::Error;

pub const MAX_TURNS: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{field}: {message}")]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

impl FieldError {
    pub fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}

/// Validate a parsed call. Enum values are already checked by serde.
pub fn validate_call(call: &Call) -> Result<(), Vec<FieldError>> {
    let mut errors = Vec::new();

    if call.turns.is_empty() {
        errors.push(FieldError::new("turns", "must contain at least one turn"));
    }

    if call.turns.len() > MAX_TURNS {
        errors.push(FieldError::new(
            "turns",
            format!("must contain at most {MAX_TURNS} turns"),
        ));
    }

    for (index, turn) in call.turns.iter().enumerate() {
        let expected = (index + 1) as u32;
        let field = format!("turns[{index}].n");
        if turn.n != expected {
            errors.push(FieldError::new(
                field,
                format!("must be {expected}, got {}", turn.n),
            ));
        }
        if turn.text.trim().is_empty() {
            errors.push(FieldError::new(
                format!("turns[{index}].text"),
                "must not be empty",
            ));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcript::{Language, Speaker, Turn};
    use chrono::FixedOffset;

    fn base_call(turns: Vec<Turn>) -> Call {
        let offset = FixedOffset::east_opt(6 * 3600).unwrap();
        Call {
            call_id: "S1".into(),
            agent_id: "A-01".into(),
            agent_name: "Farhana".into(),
            started_at: chrono::DateTime::parse_from_rfc3339("2026-11-20T09:05:00+06:00")
                .unwrap()
                .with_timezone(&offset),
            language: Language::En,
            customer_id: None,
            note: None,
            turns,
        }
    }

    fn turn(n: u32, speaker: Speaker, text: &str) -> Turn {
        Turn {
            n,
            speaker,
            text: text.into(),
        }
    }

    #[test]
    fn accepts_ordered_turns() {
        let call = base_call(vec![
            turn(1, Speaker::Agent, "hello"),
            turn(2, Speaker::Customer, "hi"),
        ]);
        assert!(validate_call(&call).is_ok());
    }

    #[test]
    fn rejects_empty_turns() {
        let err = validate_call(&base_call(vec![])).unwrap_err();
        assert_eq!(err[0].field, "turns");
    }

    #[test]
    fn rejects_gap_in_n() {
        let call = base_call(vec![
            turn(1, Speaker::Agent, "hello"),
            turn(3, Speaker::Customer, "hi"),
        ]);
        let err = validate_call(&call).unwrap_err();
        assert_eq!(err[0].field, "turns[1].n");
    }

    #[test]
    fn rejects_n_not_starting_at_one() {
        let call = base_call(vec![turn(2, Speaker::Agent, "hello")]);
        let err = validate_call(&call).unwrap_err();
        assert_eq!(err[0].field, "turns[0].n");
    }

    #[test]
    fn rejects_more_than_max_turns() {
        let turns: Vec<_> = (1..=201).map(|n| turn(n, Speaker::Agent, "x")).collect();
        let err = validate_call(&base_call(turns)).unwrap_err();
        assert!(err.iter().any(|e| e.field == "turns"));
    }

    #[test]
    fn rejects_empty_turn_text() {
        let call = base_call(vec![turn(1, Speaker::Agent, "  ")]);
        let err = validate_call(&call).unwrap_err();
        assert_eq!(err[0].field, "turns[0].text");
    }
}
