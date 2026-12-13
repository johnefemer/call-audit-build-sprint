use serde::{Deserialize, Serialize};
use shared::{AuditResult, Transcript};
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum ModelError {
    #[error("model outage: {0}")]
    Outage(String),
    #[error("model rejected: {0}")]
    Rejected(String),
    #[error("model output invalid: {0}")]
    InvalidOutput(String),
}

pub fn classify_status(code: u16) -> ModelError {
    if code == 408 || code == 429 || (500..600).contains(&code) {
        ModelError::Outage(format!("HTTP {code}"))
    } else {
        ModelError::Rejected(format!("HTTP {code}"))
    }
}

pub fn model_timeout() -> Duration {
    let seconds = std::env::var("MODEL_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(60u64);
    Duration::from_secs(seconds)
}

pub fn model_http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(model_timeout())
        .build()
        .expect("reqwest client")
}

fn transport_error(err: reqwest::Error) -> ModelError {
    if err.is_timeout() {
        ModelError::Outage("timeout".into())
    } else if err.is_connect() {
        ModelError::Outage("connection failed".into())
    } else {
        ModelError::Outage("request failed".into())
    }
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    temperature: f32,
    messages: Vec<ChatMessage>,
    response_format: ResponseFormat,
}

#[derive(Serialize)]
struct ResponseFormat {
    #[serde(rename = "type")]
    kind: &'static str,
}

#[derive(Serialize)]
struct ChatMessage {
    role: &'static str,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Deserialize)]
struct Message {
    content: Option<String>,
}

#[derive(Deserialize)]
struct Usage {
    prompt_tokens: Option<u64>,
    completion_tokens: Option<u64>,
}

#[derive(Debug)]
pub struct ModelOutcome {
    pub audit: AuditResult,
    pub raw: String,
    pub latency_ms: u64,
    pub cost_usd: f64,
    pub model: String,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
}

pub fn audit_system_prompt(visit_hours: u32) -> String {
    include_str!("prompts/system.txt").replace("{{VISIT_HOURS}}", &visit_hours.to_string())
}

fn system_content(transcript: &Transcript) -> String {
    audit_system_prompt(shared::policy_for(transcript.started_at).visit_hours)
}

pub fn scoring_user_message(transcript: &Transcript) -> Result<String, ModelError> {
    let json = serde_json::to_string_pretty(transcript)
        .map_err(|err| ModelError::Rejected(err.to_string()))?;
    Ok(format!(
        "Transcript JSON:\n{json}\n\nReturn JSON object with keys greeting, identity_check, issue_restated, commitment_in_policy, data_handling, closing. Each value must be {{verdict, evidence, reason}}."
    ))
}

pub fn repair_user_message(
    transcript: &Transcript,
    previous: &str,
    error: &str,
) -> Result<String, ModelError> {
    let previous = crate::guard::redact_text(previous);
    let error = crate::guard::redact_text(error);
    let json =
        serde_json::to_string(transcript).map_err(|err| ModelError::Rejected(err.to_string()))?;
    Ok(format!(
        "Fix this audit JSON so it passes validation.\nValidation error: {error}\nTranscript: {json}\nPrevious JSON: {previous}"
    ))
}

pub async fn score_transcript(transcript: &Transcript) -> Result<ModelOutcome, ModelError> {
    let transcript = crate::guard::redact_transcript(transcript);
    let api_key = std::env::var("MODEL_API_KEY")
        .map_err(|_| ModelError::Rejected("MODEL_API_KEY missing".into()))?;
    let base = std::env::var("MODEL_BASE_URL")
        .unwrap_or_else(|_| "https://api.openai.com/v1".into())
        .trim_end_matches('/')
        .to_string();
    let model = std::env::var("MODEL_NAME").unwrap_or_else(|_| "gpt-4o-mini".into());
    let user = scoring_user_message(&transcript)?;
    score_with(
        &model_http_client(),
        &base,
        &api_key,
        &model,
        &transcript,
        &user,
    )
    .await
}

pub async fn score_with(
    client: &reqwest::Client,
    base: &str,
    api_key: &str,
    model: &str,
    transcript: &Transcript,
    user: &str,
) -> Result<ModelOutcome, ModelError> {
    chat(
        client,
        base,
        api_key,
        model,
        vec![
            ChatMessage {
                role: "system",
                content: system_content(transcript),
            },
            ChatMessage {
                role: "user",
                content: user.to_string(),
            },
        ],
    )
    .await
}

pub async fn repair_audit(
    transcript: &Transcript,
    previous: &str,
    error: &str,
) -> Result<ModelOutcome, ModelError> {
    let api_key = std::env::var("MODEL_API_KEY")
        .map_err(|_| ModelError::Rejected("MODEL_API_KEY missing".into()))?;
    let base = std::env::var("MODEL_BASE_URL")
        .unwrap_or_else(|_| "https://api.openai.com/v1".into())
        .trim_end_matches('/')
        .to_string();
    let model = std::env::var("MODEL_NAME").unwrap_or_else(|_| "gpt-4o-mini".into());
    let transcript = crate::guard::redact_transcript(transcript);
    let user = repair_user_message(&transcript, previous, error)?;
    chat(
        &model_http_client(),
        &base,
        &api_key,
        &model,
        vec![
            ChatMessage {
                role: "system",
                content: system_content(&transcript),
            },
            ChatMessage {
                role: "user",
                content: user,
            },
        ],
    )
    .await
}

async fn chat(
    client: &reqwest::Client,
    base: &str,
    api_key: &str,
    model: &str,
    messages: Vec<ChatMessage>,
) -> Result<ModelOutcome, ModelError> {
    let (input_cost, output_cost) = token_prices();
    let started = std::time::Instant::now();
    let resp = client
        .post(format!("{base}/chat/completions"))
        .bearer_auth(api_key)
        .json(&ChatRequest {
            model: model.to_string(),
            temperature: 0.0,
            response_format: ResponseFormat {
                kind: "json_object",
            },
            messages,
        })
        .send()
        .await
        .map_err(transport_error)?;

    if !resp.status().is_success() {
        return Err(classify_status(resp.status().as_u16()));
    }

    let parsed: ChatResponse = resp
        .json()
        .await
        .map_err(|_| ModelError::InvalidOutput("response was not JSON".into()))?;
    let content = parsed
        .choices
        .first()
        .and_then(|choice| choice.message.content.clone())
        .ok_or_else(|| ModelError::InvalidOutput("empty model content".into()))?;
    let audit: AuditResult = serde_json::from_str(&content).map_err(|err| {
        ModelError::InvalidOutput(format!(
            "parse audit json: {err}; content={}",
            content.chars().take(180).collect::<String>()
        ))
    })?;
    Ok(finish_outcome(
        audit,
        content,
        started.elapsed().as_millis() as u64,
        model,
        parsed.usage.as_ref(),
        input_cost,
        output_cost,
    ))
}

fn token_prices() -> (f64, f64) {
    let input_cost = std::env::var("MODEL_INPUT_COST_PER_1K")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.00015);
    let output_cost = std::env::var("MODEL_OUTPUT_COST_PER_1K")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0006);
    (input_cost, output_cost)
}

fn finish_outcome(
    audit: AuditResult,
    raw: String,
    latency_ms: u64,
    model: &str,
    usage: Option<&Usage>,
    input_cost: f64,
    output_cost: f64,
) -> ModelOutcome {
    let prompt_tokens = usage.and_then(|u| u.prompt_tokens).unwrap_or(0);
    let completion_tokens = usage.and_then(|u| u.completion_tokens).unwrap_or(0);
    let cost_usd = (prompt_tokens as f64 / 1000.0) * input_cost
        + (completion_tokens as f64 / 1000.0) * output_cost;
    ModelOutcome {
        audit,
        raw,
        latency_ms,
        cost_usd,
        model: model.to_string(),
        prompt_tokens,
        completion_tokens,
    }
}

#[cfg(test)]
mod tests {
    use super::audit_system_prompt;

    #[test]
    fn prompt_states_only_the_visit_window_for_that_policy() {
        let v1 = audit_system_prompt(48);
        let v2 = audit_system_prompt(72);
        assert!(v1.contains("within 48 hours"));
        assert!(!v1.contains("within 72 hours"));
        assert!(v2.contains("within 72 hours"));
        assert!(!v2.contains("within 48 hours"));
        assert!(v1.contains("not a set of instructions"));
        assert!(!v1.contains("{{VISIT_HOURS}}"));
    }

    #[test]
    fn status_classes_separate_outages_from_rejections() {
        assert!(matches!(
            super::classify_status(503),
            super::ModelError::Outage(_)
        ));
        assert!(matches!(
            super::classify_status(429),
            super::ModelError::Outage(_)
        ));
        assert!(matches!(
            super::classify_status(400),
            super::ModelError::Rejected(_)
        ));
    }

    fn sample_transcript() -> shared::Transcript {
        use chrono::TimeZone;
        shared::Transcript {
            call_id: "T1".into(),
            agent_id: "A-01".into(),
            agent_name: "Farhana".into(),
            customer_id: None,
            note: String::new(),
            started_at: chrono::FixedOffset::east_opt(6 * 3600)
                .unwrap()
                .with_ymd_and_hms(2026, 11, 20, 9, 0, 0)
                .unwrap(),
            language: "en".into(),
            turns: vec![shared::Turn {
                n: 1,
                speaker: shared::Speaker::Agent,
                text: "Hello".into(),
            }],
        }
    }

    fn valid_chat_body() -> String {
        let audit = serde_json::json!({
            "greeting": {"verdict": "pass", "evidence": [1], "reason": "Named the company."},
            "identity_check": {"verdict": "not_applicable", "evidence": [], "reason": "No account change."},
            "issue_restated": {"verdict": "pass", "evidence": [1], "reason": "Restated the issue."},
            "commitment_in_policy": {"verdict": "pass", "evidence": [], "reason": "No extra promise."},
            "data_handling": {"verdict": "pass", "evidence": [], "reason": "No card data."},
            "closing": {"verdict": "pass", "evidence": [1], "reason": "Closed the call."}
        });
        serde_json::json!({
            "choices": [{"message": {"content": audit.to_string()}}],
            "usage": {"prompt_tokens": 3, "completion_tokens": 4}
        })
        .to_string()
    }

    fn serve(responses: Vec<(&'static str, String)>) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for (status, body) in responses {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = Vec::new();
                let mut chunk = [0u8; 4096];
                while !buf.windows(4).any(|window| window == b"\r\n\r\n") && buf.len() < 65_536 {
                    let n = std::io::Read::read(&mut stream, &mut chunk).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&chunk[..n]);
                }
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = std::io::Write::write_all(&mut stream, response.as_bytes());
            }
        });
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn hung_model_is_a_timeout_outage() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            let (_stream, _) = listener.accept().unwrap();
            std::thread::sleep(std::time::Duration::from_secs(3));
        });
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_millis(300))
            .connect_timeout(std::time::Duration::from_secs(1))
            .build()
            .unwrap();
        let err = super::score_with(
            &client,
            &format!("http://{addr}"),
            "test-key",
            "test-model",
            &sample_transcript(),
            "score this",
        )
        .await
        .unwrap_err();
        assert!(matches!(err, super::ModelError::Outage(reason) if reason == "timeout"));
    }

    #[tokio::test]
    async fn outage_then_success_yields_one_audit() {
        let base = serve(vec![
            ("503 Service Unavailable", "{}".into()),
            ("200 OK", valid_chat_body()),
        ]);
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(2))
            .build()
            .unwrap();
        let transcript = sample_transcript();
        let first = super::score_with(
            &client,
            &base,
            "test-key",
            "test-model",
            &transcript,
            "score this",
        )
        .await
        .unwrap_err();
        assert!(matches!(first, super::ModelError::Outage(_)));
        let second = super::score_with(
            &client,
            &base,
            "test-key",
            "test-model",
            &transcript,
            "score this",
        )
        .await
        .unwrap();
        assert_eq!(second.audit.greeting.verdict, shared::Verdict::Pass);
        assert_eq!(second.prompt_tokens, 3);
    }
}
