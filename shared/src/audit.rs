use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ChecklistItem {
    Greeting,
    IdentityCheck,
    IssueRestated,
    CommitmentInPolicy,
    DataHandling,
    Closing,
}

impl ChecklistItem {
    pub const ALL: [ChecklistItem; 6] = [
        Self::Greeting,
        Self::IdentityCheck,
        Self::IssueRestated,
        Self::CommitmentInPolicy,
        Self::DataHandling,
        Self::Closing,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Greeting => "greeting",
            Self::IdentityCheck => "identity_check",
            Self::IssueRestated => "issue_restated",
            Self::CommitmentInPolicy => "commitment_in_policy",
            Self::DataHandling => "data_handling",
            Self::Closing => "closing",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Pass,
    Fail,
    NotApplicable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ItemResult {
    pub verdict: Verdict,
    pub evidence: Vec<u32>,
    pub reason: String,
}

/// Model output: exactly the six checklist items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AuditResult {
    pub greeting: ItemResult,
    pub identity_check: ItemResult,
    pub issue_restated: ItemResult,
    pub commitment_in_policy: ItemResult,
    pub data_handling: ItemResult,
    pub closing: ItemResult,
}

impl AuditResult {
    pub fn get(&self, item: ChecklistItem) -> &ItemResult {
        match item {
            ChecklistItem::Greeting => &self.greeting,
            ChecklistItem::IdentityCheck => &self.identity_check,
            ChecklistItem::IssueRestated => &self.issue_restated,
            ChecklistItem::CommitmentInPolicy => &self.commitment_in_policy,
            ChecklistItem::DataHandling => &self.data_handling,
            ChecklistItem::Closing => &self.closing,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (ChecklistItem, &ItemResult)> {
        ChecklistItem::ALL
            .into_iter()
            .map(|item| (item, self.get(item)))
    }
}

pub fn audit_result_json_schema() -> schemars::Schema {
    schemars::schema_for!(AuditResult)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_schema_mentions_six_items() {
        let schema = audit_result_json_schema();
        let text = serde_json::to_string(&schema).unwrap();
        for key in [
            "greeting",
            "identity_check",
            "issue_restated",
            "commitment_in_policy",
            "data_handling",
            "closing",
        ] {
            assert!(text.contains(key), "schema missing {key}");
        }
    }

    #[test]
    fn round_trips_audit_result() {
        let raw = r#"{
          "greeting": {"verdict":"pass","evidence":[1],"reason":"Agent named the company."},
          "identity_check": {"verdict":"not_applicable","evidence":[],"reason":"No account data shared."},
          "issue_restated": {"verdict":"pass","evidence":[3],"reason":"Agent restated the outage."},
          "commitment_in_policy": {"verdict":"pass","evidence":[5],"reason":"Promise stayed in policy."},
          "data_handling": {"verdict":"pass","evidence":[],"reason":"No secrets were spoken."},
          "closing": {"verdict":"fail","evidence":[7],"reason":"No next step was given."}
        }"#;
        let parsed: AuditResult = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.greeting.verdict, Verdict::Pass);
        assert_eq!(parsed.closing.verdict, Verdict::Fail);
        assert_eq!(parsed.iter().count(), 6);
    }
}
