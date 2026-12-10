use crate::audit::{AuditResult, ChecklistItem, ItemResult, Verdict};
use crate::transcript::{Call, Speaker};
use crate::validate_transcript::FieldError;

/// Validate model output against the transcript and business rules.
pub fn validate_audit_result(call: &Call, result: &AuditResult) -> Result<(), Vec<FieldError>> {
    let mut errors = Vec::new();
    let turn_numbers: std::collections::HashSet<u32> =
        call.turns.iter().map(|turn| turn.n).collect();

    for (item, item_result) in result.iter() {
        let prefix = item.as_str();
        validate_item(prefix, item, item_result, call, &turn_numbers, &mut errors);
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn validate_item(
    prefix: &str,
    item: ChecklistItem,
    item_result: &ItemResult,
    call: &Call,
    turn_numbers: &std::collections::HashSet<u32>,
    errors: &mut Vec<FieldError>,
) {
    if !is_one_sentence(&item_result.reason) {
        errors.push(FieldError::new(
            format!("{prefix}.reason"),
            "must be one sentence",
        ));
    }

    for n in &item_result.evidence {
        if !turn_numbers.contains(n) {
            errors.push(FieldError::new(
                format!("{prefix}.evidence"),
                format!("turn {n} does not exist in the transcript"),
            ));
        }
    }

    if item == ChecklistItem::Greeting
        && matches!(item_result.verdict, Verdict::Pass | Verdict::Fail)
        && !item_result.evidence.contains(&1)
    {
        errors.push(FieldError::new(
            format!("{prefix}.evidence"),
            "greeting evidence must include turn 1",
        ));
    }

    if matches!(item_result.verdict, Verdict::Pass | Verdict::Fail)
        && needs_agent_evidence(item)
        && !evidence_includes_agent_turn(call, &item_result.evidence)
    {
        errors.push(FieldError::new(
            format!("{prefix}.evidence"),
            "pass or fail evidence must include an agent turn",
        ));
    }
}

fn needs_agent_evidence(item: ChecklistItem) -> bool {
    // data_handling can pass with empty evidence when nothing sensitive was spoken.
    !matches!(item, ChecklistItem::DataHandling)
}

fn evidence_includes_agent_turn(call: &Call, evidence: &[u32]) -> bool {
    evidence.iter().any(|n| {
        call.turns
            .iter()
            .any(|turn| turn.n == *n && turn.speaker == Speaker::Agent)
    })
}

fn is_one_sentence(reason: &str) -> bool {
    let trimmed = reason.trim();
    if trimmed.is_empty() || trimmed.contains('\n') {
        return false;
    }
    let endings = trimmed.matches(['.', '!', '?']).count();
    endings == 1 && trimmed.ends_with(['.', '!', '?'])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcript::{Language, Turn};
    use chrono::FixedOffset;

    fn call_with_turns(turns: Vec<Turn>) -> Call {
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

    fn ok_item(evidence: Vec<u32>) -> ItemResult {
        ItemResult {
            verdict: Verdict::Pass,
            evidence,
            reason: "The agent met the rule.".into(),
        }
    }

    fn sample_result(greeting_evidence: Vec<u32>) -> AuditResult {
        AuditResult {
            greeting: ok_item(greeting_evidence),
            identity_check: ItemResult {
                verdict: Verdict::NotApplicable,
                evidence: vec![],
                reason: "No account data was shared.".into(),
            },
            issue_restated: ok_item(vec![3]),
            commitment_in_policy: ok_item(vec![3]),
            data_handling: ItemResult {
                verdict: Verdict::Pass,
                evidence: vec![],
                reason: "No secrets were spoken.".into(),
            },
            closing: ok_item(vec![3]),
        }
    }

    #[test]
    fn accepts_valid_result() {
        let call = call_with_turns(vec![
            turn(1, Speaker::Agent, "hello"),
            turn(2, Speaker::Customer, "hi"),
            turn(3, Speaker::Agent, "done"),
        ]);
        assert!(validate_audit_result(&call, &sample_result(vec![1])).is_ok());
    }

    #[test]
    fn rejects_missing_evidence_turn() {
        let call = call_with_turns(vec![turn(1, Speaker::Agent, "hello")]);
        let mut result = sample_result(vec![1]);
        result.closing.evidence = vec![9];
        let err = validate_audit_result(&call, &result).unwrap_err();
        assert!(err.iter().any(|e| e.field == "closing.evidence"));
    }

    #[test]
    fn rejects_multi_sentence_reason() {
        let call = call_with_turns(vec![
            turn(1, Speaker::Agent, "hello"),
            turn(2, Speaker::Customer, "hi"),
            turn(3, Speaker::Agent, "done"),
        ]);
        let mut result = sample_result(vec![1]);
        result.greeting.reason = "One. Two.".into();
        let err = validate_audit_result(&call, &result).unwrap_err();
        assert!(err.iter().any(|e| e.field == "greeting.reason"));
    }

    #[test]
    fn rejects_greeting_without_turn_one() {
        let call = call_with_turns(vec![
            turn(1, Speaker::Agent, "hello"),
            turn(2, Speaker::Customer, "hi"),
            turn(3, Speaker::Agent, "done"),
        ]);
        let err = validate_audit_result(&call, &sample_result(vec![3])).unwrap_err();
        assert!(err.iter().any(|e| e.field == "greeting.evidence"));
    }

    #[test]
    fn rejects_pass_with_only_customer_evidence() {
        let call = call_with_turns(vec![
            turn(1, Speaker::Agent, "hello"),
            turn(2, Speaker::Customer, "hi"),
            turn(3, Speaker::Agent, "done"),
        ]);
        let mut result = sample_result(vec![1]);
        result.issue_restated.evidence = vec![2];
        let err = validate_audit_result(&call, &result).unwrap_err();
        assert!(err.iter().any(|e| e.field == "issue_restated.evidence"));
    }
}
