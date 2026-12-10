use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

pub const CHECKLIST_KEYS: [&str; 6] = [
    "greeting",
    "identity_check",
    "issue_restated",
    "commitment_in_policy",
    "data_handling",
    "closing",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Speaker {
    Agent,
    Customer,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Turn {
    pub n: u32,
    pub speaker: Speaker,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Transcript {
    pub call_id: String,
    pub agent_id: String,
    pub agent_name: String,
    pub started_at: DateTime<FixedOffset>,
    pub language: String,
    pub turns: Vec<Turn>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Pass,
    Fail,
    NotApplicable,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ItemResult {
    pub verdict: Verdict,
    #[serde(deserialize_with = "deserialize_evidence")]
    pub evidence: Vec<u32>,
    pub reason: String,
}

fn deserialize_evidence<'de, D>(deserializer: D) -> Result<Vec<u32>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum EvidenceIn {
        Nums(Vec<u32>),
        Num(u32),
        Strs(Vec<String>),
        Text(String),
        Null,
    }

    match EvidenceIn::deserialize(deserializer)? {
        EvidenceIn::Nums(v) => Ok(v),
        EvidenceIn::Num(n) => Ok(vec![n]),
        EvidenceIn::Strs(v) => Ok(v
            .into_iter()
            .filter_map(|s| s.trim().parse::<u32>().ok())
            .collect()),
        EvidenceIn::Text(s) => {
            let t = s.trim();
            if t.is_empty() {
                return Ok(vec![]);
            }
            // Prefer explicit turn numbers; ignore prose evidence.
            let nums: Vec<u32> = t
                .split(|c: char| !c.is_ascii_digit())
                .filter(|p| !p.is_empty())
                .filter_map(|p| p.parse().ok())
                .collect();
            Ok(nums)
        }
        EvidenceIn::Null => Ok(vec![]),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuditResult {
    pub greeting: ItemResult,
    pub identity_check: ItemResult,
    pub issue_restated: ItemResult,
    pub commitment_in_policy: ItemResult,
    pub data_handling: ItemResult,
    pub closing: ItemResult,
}

impl AuditResult {
    pub fn items(&self) -> BTreeMap<&'static str, &ItemResult> {
        BTreeMap::from([
            ("greeting", &self.greeting),
            ("identity_check", &self.identity_check),
            ("issue_restated", &self.issue_restated),
            ("commitment_in_policy", &self.commitment_in_policy),
            ("data_handling", &self.data_handling),
            ("closing", &self.closing),
        ])
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AuditValidationError {
    #[error("item {0}: reason must be a non-empty single sentence")]
    EmptyReason(&'static str),
    #[error("item {0}: evidence turn {1} does not exist on the transcript")]
    MissingTurn(&'static str, u32),
}

pub fn validate_audit(transcript: &Transcript, audit: &AuditResult) -> Result<(), AuditValidationError> {
    let turn_ns: std::collections::HashSet<u32> = transcript.turns.iter().map(|t| t.n).collect();
    for (key, item) in audit.items() {
        let reason = item.reason.trim();
        if reason.is_empty() || reason.contains('\n') {
            return Err(AuditValidationError::EmptyReason(key));
        }
        for n in &item.evidence {
            if !turn_ns.contains(n) {
                return Err(AuditValidationError::MissingTurn(key, *n));
            }
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditJob {
    pub call_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn sample_transcript() -> Transcript {
        Transcript {
            call_id: "S1".into(),
            agent_id: "A-01".into(),
            agent_name: "Farhana".into(),
            started_at: FixedOffset::east_opt(6 * 3600)
                .unwrap()
                .with_ymd_and_hms(2026, 11, 20, 9, 5, 0)
                .unwrap(),
            language: "en".into(),
            turns: vec![
                Turn {
                    n: 1,
                    speaker: Speaker::Agent,
                    text: "Hello Tarango Net, Farhana speaking.".into(),
                },
                Turn {
                    n: 2,
                    speaker: Speaker::Customer,
                    text: "Hi".into(),
                },
            ],
        }
    }

    fn ok_item(evidence: Vec<u32>) -> ItemResult {
        ItemResult {
            verdict: Verdict::Pass,
            evidence,
            reason: "Looks good.".into(),
        }
    }

    #[test]
    fn rejects_missing_evidence_turn() {
        let t = sample_transcript();
        let audit = AuditResult {
            greeting: ok_item(vec![1]),
            identity_check: ok_item(vec![99]),
            issue_restated: ok_item(vec![2]),
            commitment_in_policy: ok_item(vec![]),
            data_handling: ok_item(vec![]),
            closing: ok_item(vec![2]),
        };
        assert!(matches!(
            validate_audit(&t, &audit),
            Err(AuditValidationError::MissingTurn("identity_check", 99))
        ));
    }

    #[test]
    fn accepts_valid_audit() {
        let t = sample_transcript();
        let audit = AuditResult {
            greeting: ok_item(vec![1]),
            identity_check: ok_item(vec![]),
            issue_restated: ok_item(vec![2]),
            commitment_in_policy: ok_item(vec![]),
            data_handling: ok_item(vec![]),
            closing: ok_item(vec![2]),
        };
        assert!(validate_audit(&t, &audit).is_ok());
    }

    #[test]
    fn rejects_empty_reason() {
        let t = sample_transcript();
        let mut audit = AuditResult {
            greeting: ok_item(vec![1]),
            identity_check: ok_item(vec![]),
            issue_restated: ok_item(vec![2]),
            commitment_in_policy: ok_item(vec![]),
            data_handling: ok_item(vec![]),
            closing: ok_item(vec![2]),
        };
        audit.greeting.reason = "   ".into();
        assert!(matches!(
            validate_audit(&t, &audit),
            Err(AuditValidationError::EmptyReason("greeting"))
        ));
    }

    #[test]
    fn evidence_accepts_string_or_empty() {
        let raw = r#"{
          "greeting": {"verdict":"pass","evidence":"Agent greeted","reason":"ok"},
          "identity_check": {"verdict":"fail","evidence":"","reason":"ok"},
          "issue_restated": {"verdict":"pass","evidence":[1],"reason":"ok"},
          "commitment_in_policy": {"verdict":"pass","evidence":2,"reason":"ok"},
          "data_handling": {"verdict":"pass","evidence":["1","2"],"reason":"ok"},
          "closing": {"verdict":"not_applicable","evidence":null,"reason":"ok"}
        }"#;
        let audit: AuditResult = serde_json::from_str(raw).unwrap();
        assert!(audit.greeting.evidence.is_empty());
        assert!(audit.identity_check.evidence.is_empty());
        assert_eq!(audit.issue_restated.evidence, vec![1]);
        assert_eq!(audit.commitment_in_policy.evidence, vec![2]);
        assert_eq!(audit.data_handling.evidence, vec![1, 2]);
        assert!(audit.closing.evidence.is_empty());
    }
}
