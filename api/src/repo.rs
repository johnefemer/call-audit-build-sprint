use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use shared::{AuditResult, Call, ChecklistItem, ItemResult, Verdict};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditStatus {
    Queued,
    Done,
    NeedsReview,
    Failed,
}

impl AuditStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Done => "done",
            Self::NeedsReview => "needs_review",
            Self::Failed => "failed",
        }
    }

    fn parse(value: &str) -> Result<Self> {
        match value {
            "queued" => Ok(Self::Queued),
            "done" => Ok(Self::Done),
            "needs_review" => Ok(Self::NeedsReview),
            "failed" => Ok(Self::Failed),
            other => anyhow::bail!("unknown audit status: {other}"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CallRow {
    pub id: Uuid,
    pub call_id: String,
    pub content_hash: String,
    pub agent_id: String,
    pub started_at: DateTime<Utc>,
    pub language: String,
    pub transcript: Call,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct CallDbRow {
    id: Uuid,
    call_id: String,
    content_hash: String,
    agent_id: String,
    started_at: DateTime<Utc>,
    language: String,
    transcript: Json<Call>,
    created_at: DateTime<Utc>,
}

impl From<CallDbRow> for CallRow {
    fn from(row: CallDbRow) -> Self {
        Self {
            id: row.id,
            call_id: row.call_id,
            content_hash: row.content_hash,
            agent_id: row.agent_id,
            started_at: row.started_at,
            language: row.language,
            transcript: row.transcript.0,
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AuditRow {
    pub id: Uuid,
    pub call_id: String,
    pub status: AuditStatus,
    pub model: Option<String>,
    pub prompt_version: Option<String>,
    pub policy_version: Option<String>,
    pub latency_ms: Option<i64>,
    pub tokens_in: Option<i64>,
    pub tokens_out: Option<i64>,
    pub cost_usd: Option<f64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct AuditDbRow {
    id: Uuid,
    call_id: String,
    status: String,
    model: Option<String>,
    prompt_version: Option<String>,
    policy_version: Option<String>,
    latency_ms: Option<i64>,
    tokens_in: Option<i64>,
    tokens_out: Option<i64>,
    cost_usd: Option<f64>,
    created_at: DateTime<Utc>,
}

impl TryFrom<AuditDbRow> for AuditRow {
    type Error = anyhow::Error;

    fn try_from(row: AuditDbRow) -> Result<Self> {
        Ok(Self {
            id: row.id,
            call_id: row.call_id,
            status: AuditStatus::parse(&row.status)?,
            model: row.model,
            prompt_version: row.prompt_version,
            policy_version: row.policy_version,
            latency_ms: row.latency_ms,
            tokens_in: row.tokens_in,
            tokens_out: row.tokens_out,
            cost_usd: row.cost_usd,
            created_at: row.created_at,
        })
    }
}

pub async fn insert_held_call(
    pool: &PgPool,
    call_id: Option<&str>,
    reason: &str,
    payload: serde_json::Value,
) -> Result<Uuid> {
    let row: (Uuid,) = sqlx::query_as(
        r#"
        INSERT INTO held_calls (call_id, reason, payload)
        VALUES ($1, $2, $3)
        RETURNING id
        "#,
    )
    .bind(call_id)
    .bind(reason)
    .bind(payload)
    .fetch_one(pool)
    .await
    .context("insert held call")?;
    Ok(row.0)
}

pub async fn insert_call(pool: &PgPool, call: &Call, content_hash: &str) -> Result<CallRow> {
    let language = match call.language {
        shared::Language::En => "en",
        shared::Language::Bn => "bn",
        shared::Language::Mixed => "mixed",
    };
    let started_at = call.started_at.with_timezone(&Utc);
    let row = sqlx::query_as::<_, CallDbRow>(
        r#"
        INSERT INTO calls (call_id, content_hash, agent_id, started_at, language, transcript)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id, call_id, content_hash, agent_id, started_at, language, transcript, created_at
        "#,
    )
    .bind(&call.call_id)
    .bind(content_hash)
    .bind(&call.agent_id)
    .bind(started_at)
    .bind(language)
    .bind(Json(call))
    .fetch_one(pool)
    .await
    .context("insert call")?;

    Ok(row.into())
}

pub async fn find_call_by_call_id(pool: &PgPool, call_id: &str) -> Result<Option<CallRow>> {
    let row = sqlx::query_as::<_, CallDbRow>(
        r#"
        SELECT id, call_id, content_hash, agent_id, started_at, language, transcript, created_at
        FROM calls
        WHERE call_id = $1
        "#,
    )
    .bind(call_id)
    .fetch_optional(pool)
    .await
    .context("find call by call_id")?;

    Ok(row.map(Into::into))
}

pub async fn insert_audit(pool: &PgPool, call_id: &str, status: AuditStatus) -> Result<AuditRow> {
    let row = sqlx::query_as::<_, AuditDbRow>(
        r#"
        INSERT INTO audits (call_id, status)
        VALUES ($1, $2)
        RETURNING id, call_id, status, model, prompt_version, policy_version,
                  latency_ms, tokens_in, tokens_out, cost_usd, created_at
        "#,
    )
    .bind(call_id)
    .bind(status.as_str())
    .fetch_one(pool)
    .await
    .context("insert audit")?;

    AuditRow::try_from(row)
}

pub async fn update_audit_status(pool: &PgPool, audit_id: Uuid, status: AuditStatus) -> Result<()> {
    let result = sqlx::query(
        r#"
        UPDATE audits
        SET status = $2
        WHERE id = $1
        "#,
    )
    .bind(audit_id)
    .bind(status.as_str())
    .execute(pool)
    .await
    .context("update audit status")?;

    anyhow::ensure!(result.rows_affected() == 1, "audit not found: {audit_id}");
    Ok(())
}

pub async fn insert_audit_items(pool: &PgPool, audit_id: Uuid, result: &AuditResult) -> Result<()> {
    for (item, item_result) in result.iter() {
        insert_one_item(pool, audit_id, item, item_result).await?;
    }
    Ok(())
}

async fn insert_one_item(
    pool: &PgPool,
    audit_id: Uuid,
    item: ChecklistItem,
    item_result: &ItemResult,
) -> Result<()> {
    let evidence: Vec<i32> = item_result.evidence.iter().map(|n| *n as i32).collect();
    let verdict = match item_result.verdict {
        Verdict::Pass => "pass",
        Verdict::Fail => "fail",
        Verdict::NotApplicable => "not_applicable",
    };

    sqlx::query(
        r#"
        INSERT INTO audit_items (audit_id, item, verdict, evidence, reason)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(audit_id)
    .bind(item.as_str())
    .bind(verdict)
    .bind(&evidence)
    .bind(&item_result.reason)
    .execute(pool)
    .await
    .with_context(|| format!("insert audit item {}", item.as_str()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use chrono::FixedOffset;
    use shared::{content_hash, Language, Speaker, Turn};

    async fn pool() -> Option<PgPool> {
        let _ = dotenvy::dotenv();
        let url = std::env::var("DATABASE_URL")
            .ok()
            .filter(|u| !u.is_empty())?;
        let pool = db::connect(&url).await.expect("connect");
        db::migrate(&pool).await.expect("migrate");
        Some(pool)
    }

    fn sample_call(call_id: &str) -> Call {
        let offset = FixedOffset::east_opt(6 * 3600).unwrap();
        Call {
            call_id: call_id.into(),
            agent_id: "A-01".into(),
            agent_name: "Farhana".into(),
            started_at: chrono::DateTime::parse_from_rfc3339("2026-11-20T09:05:00+06:00")
                .unwrap()
                .with_timezone(&offset),
            language: Language::En,
            customer_id: None,
            note: None,
            turns: vec![
                Turn {
                    n: 1,
                    speaker: Speaker::Agent,
                    text: "Hello from Tarango Net.".into(),
                },
                Turn {
                    n: 2,
                    speaker: Speaker::Customer,
                    text: "Hi.".into(),
                },
            ],
        }
    }

    fn sample_result() -> AuditResult {
        let ok = |evidence: Vec<u32>| ItemResult {
            verdict: Verdict::Pass,
            evidence,
            reason: "The agent met the rule.".into(),
        };
        AuditResult {
            greeting: ok(vec![1]),
            identity_check: ItemResult {
                verdict: Verdict::NotApplicable,
                evidence: vec![],
                reason: "No account data was shared.".into(),
            },
            issue_restated: ok(vec![1]),
            commitment_in_policy: ok(vec![1]),
            data_handling: ItemResult {
                verdict: Verdict::Pass,
                evidence: vec![],
                reason: "No secrets were spoken.".into(),
            },
            closing: ok(vec![1]),
        }
    }

    #[tokio::test]
    async fn insert_and_find_call() {
        let Some(pool) = pool().await else {
            eprintln!("skip: DATABASE_URL not set");
            return;
        };
        let call_id = format!("T-{}", Uuid::new_v4());
        let call = sample_call(&call_id);
        let hash = content_hash(&call).unwrap();
        let inserted = insert_call(&pool, &call, &hash).await.unwrap();
        let found = find_call_by_call_id(&pool, &call_id)
            .await
            .unwrap()
            .expect("row");
        assert_eq!(found.id, inserted.id);
        assert_eq!(found.content_hash, hash);
        assert_eq!(found.transcript.call_id, call_id);
    }

    #[tokio::test]
    async fn insert_audit_update_status_and_items() {
        let Some(pool) = pool().await else {
            eprintln!("skip: DATABASE_URL not set");
            return;
        };
        let call_id = format!("T-{}", Uuid::new_v4());
        let call = sample_call(&call_id);
        let hash = content_hash(&call).unwrap();
        insert_call(&pool, &call, &hash).await.unwrap();
        let audit = insert_audit(&pool, &call_id, AuditStatus::Queued)
            .await
            .unwrap();
        assert_eq!(audit.status, AuditStatus::Queued);
        update_audit_status(&pool, audit.id, AuditStatus::Done)
            .await
            .unwrap();
        insert_audit_items(&pool, audit.id, &sample_result())
            .await
            .unwrap();
        let count: (i64,) = sqlx::query_as("SELECT count(*) FROM audit_items WHERE audit_id = $1")
            .bind(audit.id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count.0, 6);
    }

    #[tokio::test]
    async fn insert_held_record_with_reason() {
        let Some(pool) = pool().await else {
            eprintln!("skip: DATABASE_URL not set");
            return;
        };
        let id = insert_held_call(
            &pool,
            Some("C012"),
            "speaker is not agent or customer",
            serde_json::json!({"call_id": "C012"}),
        )
        .await
        .unwrap();
        let row: (String,) = sqlx::query_as("SELECT reason FROM held_calls WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(row.0, "speaker is not agent or customer");
    }
}
