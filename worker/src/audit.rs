use anyhow::Context;
use shared::{validate_audit, AuditResult, Transcript};
use sqlx::PgPool;

use crate::{clickhouse, model};

pub const PROMPT_VERSION: &str = "system-v2";

/// Score a transcript in-memory (used by `evals`). Returns validated audit or error.
pub async fn score_only(
    transcript: &Transcript,
) -> anyhow::Result<(AuditResult, u64, f64, String)> {
    let first = model::score_transcript(transcript).await?;
    match validate_audit(transcript, &first.audit) {
        Ok(()) => Ok((first.audit, first.latency_ms, first.cost_usd, first.model)),
        Err(err) => {
            let repaired = model::repair_audit(transcript, &first.raw, &err.to_string()).await?;
            validate_audit(transcript, &repaired.audit)
                .map_err(|e| anyhow::anyhow!("invalid after repair: {e}"))?;
            Ok((
                repaired.audit,
                first.latency_ms + repaired.latency_ms,
                first.cost_usd + repaired.cost_usd,
                repaired.model,
            ))
        }
    }
}

pub async fn process_call(db: &PgPool, call_id: &str) -> anyhow::Result<()> {
    let claimed = sqlx::query(
        r#"
        UPDATE calls
        SET status = 'processing', review_reason = NULL
        WHERE call_id = $1 AND status IN ('pending', 'failed', 'processing')
        RETURNING call_id
        "#,
    )
    .bind(call_id)
    .fetch_optional(db)
    .await?;
    if claimed.is_none() {
        tracing::info!(call_id, "skip audit; call is not pending");
        return Ok(());
    }

    let transcript_json: serde_json::Value =
        sqlx::query_scalar("SELECT transcript FROM calls WHERE call_id = $1")
            .bind(call_id)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| anyhow::anyhow!("call not found"))?;

    let transcript: Transcript =
        serde_json::from_value(transcript_json).context("decode transcript")?;

    let first = score_with_retry(&transcript).await?;
    let (final_audit, latency_ms, cost_usd, model_name, prompt_tokens, completion_tokens) =
        match validate_audit(&transcript, &first.audit) {
            Ok(()) => (
                first.audit,
                first.latency_ms,
                first.cost_usd,
                first.model,
                first.prompt_tokens,
                first.completion_tokens,
            ),
            Err(err) => {
                tracing::warn!(call_id, error = %err, "schema validation failed; repairing");
                match model::repair_audit(&transcript, &first.raw, &err.to_string()).await {
                    Ok(repaired) => match validate_audit(&transcript, &repaired.audit) {
                        Ok(()) => (
                            repaired.audit,
                            first.latency_ms + repaired.latency_ms,
                            first.cost_usd + repaired.cost_usd,
                            repaired.model,
                            first.prompt_tokens + repaired.prompt_tokens,
                            first.completion_tokens + repaired.completion_tokens,
                        ),
                        Err(err2) => {
                            tracing::warn!(call_id, error = %err2, "repair still invalid");
                            mark_human_review(
                                db,
                                call_id,
                                &format!("schema invalid after repair: {err2}"),
                            )
                            .await?;
                            return Ok(());
                        }
                    },
                    Err(repair_err) => {
                        tracing::warn!(call_id, error = %repair_err, "repair call failed");
                        mark_human_review(db, call_id, "repair request failed").await?;
                        return Ok(());
                    }
                }
            }
        };

    persist_success(
        db,
        call_id,
        &transcript,
        &StoredAudit {
            audit: &final_audit,
            model: &model_name,
            latency_ms,
            cost_usd,
            prompt_tokens,
            completion_tokens,
        },
    )
    .await?;
    Ok(())
}

async fn score_with_retry(transcript: &Transcript) -> anyhow::Result<model::ModelOutcome> {
    let mut last = None;
    for attempt in 1..=3 {
        match model::score_transcript(transcript).await {
            Ok(outcome) => return Ok(outcome),
            Err(err) => {
                tracing::warn!(attempt, error = %err, "model attempt failed");
                last = Some(err);
                if attempt < 3 {
                    tokio::time::sleep(std::time::Duration::from_secs(attempt)).await;
                }
            }
        }
    }
    Err(last.unwrap_or_else(|| anyhow::anyhow!("model failed")))
}

async fn mark_human_review(db: &PgPool, call_id: &str, reason: &str) -> anyhow::Result<()> {
    let reason: String = reason.chars().take(500).collect();
    sqlx::query("UPDATE calls SET status = 'human_review', review_reason = $2 WHERE call_id = $1")
        .bind(call_id)
        .bind(reason)
        .execute(db)
        .await?;
    Ok(())
}

struct StoredAudit<'a> {
    audit: &'a AuditResult,
    model: &'a str,
    latency_ms: u64,
    cost_usd: f64,
    prompt_tokens: u64,
    completion_tokens: u64,
}

async fn persist_success(
    db: &PgPool,
    call_id: &str,
    transcript: &Transcript,
    stored: &StoredAudit<'_>,
) -> anyhow::Result<()> {
    let result = serde_json::to_value(stored.audit)?;
    sqlx::query(
        r#"
        INSERT INTO audits (
            call_id, result, model, latency_ms, cost_usd,
            policy_version, prompt_version, prompt_tokens, completion_tokens
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(call_id)
    .bind(result)
    .bind(stored.model)
    .bind(stored.latency_ms as i64)
    .bind(stored.cost_usd)
    .bind(shared::policy_for(transcript.started_at).version)
    .bind(PROMPT_VERSION)
    .bind(stored.prompt_tokens as i64)
    .bind(stored.completion_tokens as i64)
    .execute(db)
    .await?;

    sqlx::query("UPDATE calls SET status = 'completed' WHERE call_id = $1")
        .bind(call_id)
        .execute(db)
        .await?;

    if let Err(err) = clickhouse::insert_audit_facts(transcript, stored.audit).await {
        tracing::error!(call_id, error = %err, "clickhouse insert failed; postgres audit kept");
    }

    tracing::info!(
        call_id,
        latency_ms = stored.latency_ms,
        cost_usd = stored.cost_usd,
        model = stored.model,
        "audit completed"
    );
    Ok(())
}
