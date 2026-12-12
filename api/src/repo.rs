use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use shared::{AuditResult, Call, ChecklistItem, ItemResult, Verdict};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditStatus {
    Queued,
    Processing,
    Done,
    NeedsReview,
    Failed,
}

impl AuditStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Processing => "processing",
            Self::Done => "done",
            Self::NeedsReview => "needs_review",
            Self::Failed => "failed",
        }
    }

    fn parse(value: &str) -> Result<Self> {
        match value {
            "queued" => Ok(Self::Queued),
            "processing" => Ok(Self::Processing),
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

pub async fn find_audit_by_call_id(pool: &PgPool, call_id: &str) -> Result<Option<AuditRow>> {
    let row = sqlx::query_as::<_, AuditDbRow>(
        r#"
        SELECT id, call_id, status, model, prompt_version, policy_version,
               latency_ms, tokens_in, tokens_out, cost_usd, created_at
        FROM audits
        WHERE call_id = $1
        ORDER BY created_at DESC
        LIMIT 1
        "#,
    )
    .bind(call_id)
    .fetch_optional(pool)
    .await
    .context("find audit by call_id")?;
    row.map(AuditRow::try_from).transpose()
}

pub async fn find_audit_by_id(pool: &PgPool, audit_id: Uuid) -> Result<Option<AuditRow>> {
    let row = sqlx::query_as::<_, AuditDbRow>(
        r#"
        SELECT id, call_id, status, model, prompt_version, policy_version,
               latency_ms, tokens_in, tokens_out, cost_usd, created_at
        FROM audits
        WHERE id = $1
        "#,
    )
    .bind(audit_id)
    .fetch_optional(pool)
    .await
    .context("find audit by id")?;
    row.map(AuditRow::try_from).transpose()
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct CallListItem {
    pub call_id: String,
    pub agent_id: String,
    pub started_at: DateTime<Utc>,
    pub language: String,
    pub status: Option<String>,
    pub audit_id: Option<Uuid>,
}

pub async fn list_calls(
    pool: &PgPool,
    agent_id: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<CallListItem>> {
    let rows = sqlx::query_as::<
        _,
        (
            String,
            String,
            DateTime<Utc>,
            String,
            Option<String>,
            Option<Uuid>,
        ),
    >(
        r#"
        SELECT c.call_id, c.agent_id, c.started_at, c.language, a.status, a.id
        FROM calls c
        LEFT JOIN LATERAL (
            SELECT id, status FROM audits WHERE call_id = c.call_id ORDER BY created_at DESC LIMIT 1
        ) a ON true
        WHERE ($1::text IS NULL OR c.agent_id = $1)
        ORDER BY c.started_at DESC
        LIMIT $2 OFFSET $3
        "#,
    )
    .bind(agent_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
    .context("list calls")?;

    Ok(rows
        .into_iter()
        .map(|row| CallListItem {
            call_id: row.0,
            agent_id: row.1,
            started_at: row.2,
            language: row.3,
            status: row.4,
            audit_id: row.5,
        })
        .collect())
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ItemRow {
    pub item: String,
    pub verdict: String,
    pub evidence: Vec<i32>,
    pub reason: String,
}

pub async fn list_audit_items(pool: &PgPool, audit_id: Uuid) -> Result<Vec<ItemRow>> {
    let rows = sqlx::query_as::<_, (String, String, Vec<i32>, String)>(
        r#"
        SELECT item, verdict, evidence, reason
        FROM audit_items
        WHERE audit_id = $1
        ORDER BY item
        "#,
    )
    .bind(audit_id)
    .fetch_all(pool)
    .await
    .context("list audit items")?;
    Ok(rows
        .into_iter()
        .map(|row| ItemRow {
            item: row.0,
            verdict: row.1,
            evidence: row.2,
            reason: row.3,
        })
        .collect())
}

pub async fn stale_queued_audits(pool: &PgPool) -> Result<Vec<Uuid>> {
    sqlx::query(
        r#"
        UPDATE audits
        SET status = 'queued', claimed_at = NULL
        WHERE status = 'processing'
          AND claimed_at IS NOT NULL
          AND claimed_at < now() - interval '3 minutes'
        "#,
    )
    .execute(pool)
    .await
    .context("reset stuck processing audits")?;

    let rows: Vec<(Uuid,)> = sqlx::query_as(
        r#"
        SELECT id FROM audits
        WHERE status = 'queued' AND created_at < now() - interval '5 minutes'
        "#,
    )
    .fetch_all(pool)
    .await
    .context("list stale queued audits")?;
    Ok(rows.into_iter().map(|row| row.0).collect())
}

pub async fn purge_expired_sessions(pool: &PgPool) -> Result<u64> {
    let result = sqlx::query("DELETE FROM sessions WHERE expires_at < now()")
        .execute(pool)
        .await
        .context("purge expired sessions")?;
    Ok(result.rows_affected())
}

pub fn is_unique_violation(err: &anyhow::Error) -> bool {
    err.chain().any(|cause| {
        matches!(
            cause.downcast_ref::<sqlx::Error>(),
            Some(sqlx::Error::Database(db)) if db.code().as_deref() == Some("23505")
        )
    })
}

#[allow(dead_code)]
pub async fn count_items(pool: &PgPool, audit_id: Uuid) -> Result<i64> {
    let row: (i64,) = sqlx::query_as("SELECT count(*) FROM audit_items WHERE audit_id = $1")
        .bind(audit_id)
        .fetch_one(pool)
        .await
        .context("count audit items")?;
    Ok(row.0)
}

#[allow(dead_code, clippy::too_many_arguments)]
pub async fn save_audit_outcome(
    pool: &PgPool,
    audit_id: Uuid,
    status: AuditStatus,
    model: &str,
    model_version: &str,
    prompt_version: &str,
    policy_version: &str,
    latency_ms: i64,
    tokens_in: i64,
    tokens_out: i64,
    cost_usd: f64,
    result: Option<&AuditResult>,
) -> Result<()> {
    if count_items(pool, audit_id).await? > 0 {
        return Ok(());
    }
    sqlx::query(
        r#"
        UPDATE audits
        SET status = $2, model = $3, model_version = $4, prompt_version = $5,
            policy_version = $6, latency_ms = $7, tokens_in = $8, tokens_out = $9, cost_usd = $10
        WHERE id = $1
        "#,
    )
    .bind(audit_id)
    .bind(status.as_str())
    .bind(model)
    .bind(model_version)
    .bind(prompt_version)
    .bind(policy_version)
    .bind(latency_ms)
    .bind(tokens_in)
    .bind(tokens_out)
    .bind(cost_usd)
    .execute(pool)
    .await
    .context("save audit outcome")?;
    if let Some(result) = result {
        insert_audit_items(pool, audit_id, result).await?;
    }
    Ok(())
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct MetricsRow {
    pub done: i64,
    pub needs_review: i64,
    pub failed: i64,
    pub held: i64,
    pub avg_latency_ms: Option<f64>,
    pub avg_cost_usd: Option<f64>,
}

pub async fn metrics(pool: &PgPool, agent_id: Option<&str>) -> Result<MetricsRow> {
    let row: (i64, i64, i64, Option<f64>, Option<f64>) = sqlx::query_as(
        r#"
        SELECT
            COUNT(*) FILTER (WHERE a.status = 'done'),
            COUNT(*) FILTER (WHERE a.status = 'needs_review'),
            COUNT(*) FILTER (WHERE a.status = 'failed'),
            AVG(a.latency_ms)::float8,
            AVG(a.cost_usd)::float8
        FROM audits a
        JOIN calls c ON c.call_id = a.call_id
        WHERE ($1::text IS NULL OR c.agent_id = $1)
        "#,
    )
    .bind(agent_id)
    .fetch_one(pool)
    .await
    .context("metrics query")?;
    let held: (i64,) = if agent_id.is_none() {
        sqlx::query_as("SELECT count(*) FROM held_calls")
            .fetch_one(pool)
            .await
            .context("held count")?
    } else {
        (0,)
    };
    Ok(MetricsRow {
        done: row.0,
        needs_review: row.1,
        failed: row.2,
        held: held.0,
        avg_latency_ms: row.3,
        avg_cost_usd: row.4,
    })
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct RateRow {
    pub key: String,
    pub pass_rate: Option<f64>,
    pub counted: i64,
}

pub async fn pass_rate_by_item(pool: &PgPool, agent_id: Option<&str>) -> Result<Vec<RateRow>> {
    rate_query(
        pool,
        agent_id,
        r#"
        SELECT i.item,
               AVG(CASE WHEN i.verdict = 'pass' THEN 1.0 WHEN i.verdict = 'fail' THEN 0.0 END)::float8,
               COUNT(*) FILTER (WHERE i.verdict <> 'not_applicable')
        FROM audit_items i
        JOIN audits a ON a.id = i.audit_id
        JOIN calls c ON c.call_id = a.call_id
        WHERE ($1::text IS NULL OR c.agent_id = $1)
        GROUP BY i.item
        ORDER BY i.item
        "#,
    )
    .await
}

pub async fn pass_rate_by_agent(pool: &PgPool, agent_id: Option<&str>) -> Result<Vec<RateRow>> {
    rate_query(
        pool,
        agent_id,
        r#"
        SELECT c.agent_id,
               AVG(CASE WHEN i.verdict = 'pass' THEN 1.0 WHEN i.verdict = 'fail' THEN 0.0 END)::float8,
               COUNT(*) FILTER (WHERE i.verdict <> 'not_applicable')
        FROM audit_items i
        JOIN audits a ON a.id = i.audit_id
        JOIN calls c ON c.call_id = a.call_id
        WHERE ($1::text IS NULL OR c.agent_id = $1)
        GROUP BY c.agent_id
        ORDER BY c.agent_id
        "#,
    )
    .await
}

pub async fn pass_rate_by_day(pool: &PgPool, agent_id: Option<&str>) -> Result<Vec<RateRow>> {
    rate_query(
        pool,
        agent_id,
        r#"
        SELECT to_char(c.started_at AT TIME ZONE 'Asia/Dhaka', 'YYYY-MM-DD'),
               AVG(CASE WHEN i.verdict = 'pass' THEN 1.0 WHEN i.verdict = 'fail' THEN 0.0 END)::float8,
               COUNT(*) FILTER (WHERE i.verdict <> 'not_applicable')
        FROM audit_items i
        JOIN audits a ON a.id = i.audit_id
        JOIN calls c ON c.call_id = a.call_id
        WHERE ($1::text IS NULL OR c.agent_id = $1)
        GROUP BY 1
        ORDER BY 1
        "#,
    )
    .await
}

async fn rate_query(
    pool: &PgPool,
    agent_id: Option<&str>,
    sql: &'static str,
) -> Result<Vec<RateRow>> {
    let rows = sqlx::query_as::<_, (String, Option<f64>, i64)>(sql)
        .bind(agent_id)
        .fetch_all(pool)
        .await
        .context("pass rate query")?; // decode averages as float8
    Ok(rows
        .into_iter()
        .map(|row| RateRow {
            key: row.0,
            pass_rate: row.1,
            counted: row.2,
        })
        .collect())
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
