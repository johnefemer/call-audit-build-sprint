use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Speaker {
    Agent,
    Customer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    En,
    Bn,
    Mixed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    pub n: u32,
    pub speaker: Speaker,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Call {
    pub call_id: String,
    pub agent_id: String,
    pub agent_name: String,
    pub started_at: DateTime<FixedOffset>,
    pub language: Language,
    #[serde(default)]
    pub customer_id: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    pub turns: Vec<Turn>,
}

pub fn parse_calls(json: &str) -> Result<Vec<Call>, serde_json::Error> {
    serde_json::from_str(json)
}

pub fn parse_call(json: &str) -> Result<Call, serde_json::Error> {
    serde_json::from_str(json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn sample_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/sample-calls.json")
    }

    #[test]
    fn parses_sample_calls_json() {
        let raw = fs::read_to_string(sample_path()).expect("read sample-calls.json");
        let calls = parse_calls(&raw).expect("parse sample calls");
        assert_eq!(calls.len(), 3);
        assert_eq!(calls[0].call_id, "S1");
        assert_eq!(calls[0].language, Language::En);
        assert_eq!(calls[0].turns[0].n, 1);
        assert_eq!(calls[0].turns[0].speaker, Speaker::Agent);
        assert!(calls[0].turns[0].text.contains("Tarango Net"));
        assert!(calls[0].customer_id.is_none());
        assert!(calls[0].note.is_none());
    }

    #[test]
    fn parses_export_shaped_call() {
        let raw = r#"{
          "call_id": "C001",
          "agent_id": "A-01",
          "agent_name": "Farhana",
          "customer_id": "TN-48213",
          "started_at": "2026-11-27T09:12:00+06:00",
          "language": "en",
          "note": "Line fault.",
          "turns": [{"n": 1, "speaker": "agent", "text": "Hello"}]
        }"#;
        let call = parse_call(raw).expect("parse export shape");
        assert_eq!(call.customer_id.as_deref(), Some("TN-48213"));
        assert_eq!(call.note.as_deref(), Some("Line fault."));
    }

    #[test]
    fn parses_null_customer_id() {
        let raw = r#"{
          "call_id": "C003",
          "agent_id": "A-01",
          "agent_name": "Farhana",
          "customer_id": null,
          "started_at": "2026-11-27T09:12:00+06:00",
          "language": "en",
          "note": "Wrong number.",
          "turns": [{"n": 1, "speaker": "agent", "text": "Hello"}]
        }"#;
        let call = parse_call(raw).expect("parse null customer");
        assert!(call.customer_id.is_none());
    }
}
