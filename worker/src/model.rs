use anyhow::{anyhow, Context};
use serde::{Deserialize, Serialize};
use shared::{AuditResult, Transcript};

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

pub async fn score_transcript(transcript: &Transcript) -> anyhow::Result<ModelOutcome> {
    let api_key = std::env::var("MODEL_API_KEY").context("MODEL_API_KEY")?;
    let base = std::env::var("MODEL_BASE_URL")
        .unwrap_or_else(|_| "https://api.openai.com/v1".into())
        .trim_end_matches('/')
        .to_string();
    let model = std::env::var("MODEL_NAME").unwrap_or_else(|_| "gpt-4o-mini".into());
    let (input_cost, output_cost) = token_prices();

    let system = system_content(transcript);
    let user = format!(
        "Transcript JSON:\n{}\n\nReturn JSON object with keys greeting, identity_check, issue_restated, commitment_in_policy, data_handling, closing. Each value must be {{verdict, evidence, reason}}.",
        serde_json::to_string_pretty(transcript)?
    );

    let client = reqwest::Client::new();
    let started = std::time::Instant::now();
    let resp = client
        .post(format!("{base}/chat/completions"))
        .bearer_auth(api_key)
        .json(&ChatRequest {
            model: model.clone(),
            temperature: 0.0,
            response_format: ResponseFormat {
                kind: "json_object",
            },
            messages: vec![
                ChatMessage {
                    role: "system",
                    content: system.to_string(),
                },
                ChatMessage {
                    role: "user",
                    content: user,
                },
            ],
        })
        .send()
        .await
        .context("model http")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(anyhow!("model status {status}: {body}"));
    }

    let parsed: ChatResponse = resp.json().await.context("model json")?;
    let content = parsed
        .choices
        .first()
        .and_then(|c| c.message.content.clone())
        .ok_or_else(|| anyhow!("empty model content"))?;

    let audit: AuditResult = serde_json::from_str(&content).map_err(|err| {
        anyhow!(
            "parse audit json: {err}; content={}",
            content.chars().take(400).collect::<String>()
        )
    })?;
    Ok(finish_outcome(
        audit,
        content,
        started.elapsed().as_millis() as u64,
        &model,
        parsed.usage.as_ref(),
        input_cost,
        output_cost,
    ))
}

pub async fn repair_audit(
    transcript: &Transcript,
    previous: &str,
    error: &str,
) -> anyhow::Result<ModelOutcome> {
    let api_key = std::env::var("MODEL_API_KEY").context("MODEL_API_KEY")?;
    let base = std::env::var("MODEL_BASE_URL")
        .unwrap_or_else(|_| "https://api.openai.com/v1".into())
        .trim_end_matches('/')
        .to_string();
    let model = std::env::var("MODEL_NAME").unwrap_or_else(|_| "gpt-4o-mini".into());
    let (input_cost, output_cost) = token_prices();

    let client = reqwest::Client::new();
    let started = std::time::Instant::now();
    let resp = client
        .post(format!("{base}/chat/completions"))
        .bearer_auth(api_key)
        .json(&ChatRequest {
            model: model.clone(),
            temperature: 0.0,
            response_format: ResponseFormat { kind: "json_object" },
            messages: vec![
                ChatMessage {
                    role: "system",
                    content: system_content(transcript),
                },
                ChatMessage {
                    role: "user",
                    content: format!(
                        "Fix this audit JSON so it passes validation.\nValidation error: {error}\nTranscript: {}\nPrevious JSON: {previous}",
                        serde_json::to_string(transcript)?
                    ),
                },
            ],
        })
        .send()
        .await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(anyhow!("repair status {status}: {body}"));
    }

    let parsed: ChatResponse = resp.json().await?;
    let content = parsed
        .choices
        .first()
        .and_then(|c| c.message.content.clone())
        .ok_or_else(|| anyhow!("empty repair content"))?;
    let audit: AuditResult = serde_json::from_str(&content)?;
    Ok(finish_outcome(
        audit,
        content,
        started.elapsed().as_millis() as u64,
        &model,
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
}
