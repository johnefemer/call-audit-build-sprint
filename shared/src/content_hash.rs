use crate::transcript::Call;
use sha2::{Digest, Sha256};

/// SHA-256 hex digest of the canonical JSON form of a call (serde field order).
pub fn content_hash(call: &Call) -> Result<String, serde_json::Error> {
    let bytes = serde_json::to_vec(call)?;
    let digest = Sha256::digest(bytes);
    Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcript::{parse_calls, Language, Speaker, Turn};
    use chrono::FixedOffset;
    use std::fs;
    use std::path::PathBuf;

    fn sample_call() -> Call {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/sample-calls.json");
        let raw = fs::read_to_string(path).unwrap();
        parse_calls(&raw).unwrap().remove(0)
    }

    #[test]
    fn is_stable_for_same_call() {
        let call = sample_call();
        let first = content_hash(&call).unwrap();
        let second = content_hash(&call).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.len(), 64);
    }

    #[test]
    fn changes_when_transcript_changes() {
        let mut call = sample_call();
        let before = content_hash(&call).unwrap();
        call.turns[0].text.push('!');
        let after = content_hash(&call).unwrap();
        assert_ne!(before, after);
    }

    #[test]
    fn ignores_unrelated_construction_order() {
        let offset = FixedOffset::east_opt(6 * 3600).unwrap();
        let a = Call {
            call_id: "X".into(),
            agent_id: "A".into(),
            agent_name: "N".into(),
            started_at: chrono::DateTime::parse_from_rfc3339("2026-11-20T09:05:00+06:00")
                .unwrap()
                .with_timezone(&offset),
            language: Language::En,
            customer_id: None,
            note: None,
            turns: vec![Turn {
                n: 1,
                speaker: Speaker::Agent,
                text: "hi".into(),
            }],
        };
        let b = a.clone();
        assert_eq!(content_hash(&a).unwrap(), content_hash(&b).unwrap());
    }
}
