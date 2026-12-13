use anyhow::Context;
use shared::{AuditResult, Transcript};

pub async fn ensure_schema() -> anyhow::Result<()> {
    let url = clickhouse_url();
    let client = reqwest::Client::new();
    let ddl = r#"
        CREATE TABLE IF NOT EXISTS audit_facts (
            call_id String,
            agent_id String,
            day Date,
            checklist_item String,
            verdict String,
            started_at DateTime64(3, 'UTC'),
            recorded_at DateTime64(3, 'UTC')
        ) ENGINE = MergeTree
        ORDER BY (day, checklist_item, agent_id, call_id)
    "#;
    let resp = client
        .post(&url)
        .body(ddl)
        .send()
        .await
        .context("clickhouse ddl request")?;
    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        anyhow::bail!("clickhouse ddl failed: {body}");
    }
    let alter = "ALTER TABLE audit_facts ADD COLUMN IF NOT EXISTS recorded_at DateTime64(3, 'UTC') DEFAULT now64(3)";
    let alter_resp = client
        .post(&url)
        .body(alter)
        .send()
        .await
        .context("clickhouse alter request")?;
    if !alter_resp.status().is_success() {
        let body = alter_resp.text().await.unwrap_or_default();
        anyhow::bail!("clickhouse alter failed: {body}");
    }
    Ok(())
}

pub async fn insert_audit_facts(
    transcript: &Transcript,
    audit: &AuditResult,
) -> anyhow::Result<()> {
    let url = format!(
        "{}?query={}",
        clickhouse_url(),
        urlencoding("INSERT INTO audit_facts FORMAT JSONEachRow")
    );
    let dhaka = chrono::FixedOffset::east_opt(6 * 3600).expect("dhaka offset");
    let day = transcript.started_at.with_timezone(&dhaka).date_naive();
    let started_at = transcript
        .started_at
        .with_timezone(&chrono::Utc)
        .format("%Y-%m-%d %H:%M:%S%.3f")
        .to_string();
    let recorded_at = chrono::Utc::now()
        .format("%Y-%m-%d %H:%M:%S%.3f")
        .to_string();

    let mut lines = Vec::new();
    for (item, result) in audit.items() {
        let verdict = match result.verdict {
            shared::Verdict::Pass => "pass",
            shared::Verdict::Fail => "fail",
            shared::Verdict::NotApplicable => "not_applicable",
        };
        lines.push(serde_json::json!({
            "call_id": transcript.call_id,
            "agent_id": transcript.agent_id,
            "day": day.to_string(),
            "checklist_item": item,
            "verdict": verdict,
            "started_at": started_at,
            "recorded_at": recorded_at,
        }));
    }
    let body = lines
        .into_iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join("\n");

    let client = reqwest::Client::new();
    let resp = client
        .post(url)
        .header("Content-Type", "application/json")
        .body(body)
        .send()
        .await
        .context("clickhouse insert")?;
    if !resp.status().is_success() {
        let text = resp.text().await.unwrap_or_default();
        anyhow::bail!("clickhouse insert failed: {text}");
    }
    Ok(())
}

fn clickhouse_url() -> String {
    std::env::var("CLICKHOUSE_URL")
        .unwrap_or_else(|_| "http://default:clickhouse@localhost:8123".into())
}

fn urlencoding(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
            ' ' => "%20".to_string(),
            _ => format!("%{:02X}", c as u8),
        })
        .collect()
}
