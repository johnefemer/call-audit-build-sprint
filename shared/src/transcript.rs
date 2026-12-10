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
    }
}
