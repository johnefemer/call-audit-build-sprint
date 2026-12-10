use anyhow::Context;
use shared::{validate_audit, AuditResult, Transcript};
use sqlx::PgPool;

use crate::{clickhouse, model};

/// Score a transcript in-memory (used by `evals`). Returns validated audit or error.
pub async fn score_only(transcript: &Transcript) -> anyhow::Result<(AuditResult, u64, f64, String)> {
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
    sqlx::query("UPDATE calls SET status = 'processing' WHERE call_id = $1")
        .bind(call_id)
        .execute(db)
        .await?;

    let transcript_json: serde_json::Value = sqlx::query_scalar(
        "SELECT transcript FROM calls WHERE call_id = $1",
    )
    .bind(call_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| anyhow::anyhow!("call not found"))?;

    let transcript: Transcript =
        serde_json::from_value(transcript_json).context("decode transcript")?;

    let first = model::score_transcript(&transcript).await?;
    let (final_audit, latency_ms, cost_usd, model_name) =
        match validate_audit(&transcript, &first.audit) {
            Ok(()) => (first.audit, first.latency_ms, first.cost_usd, first.model),
            Err(err) => {
                tracing::warn!(call_id, error = %err, "schema validation failed; repairing");
                match model::repair_audit(&transcript, &first.raw, &err.to_string()).await {
                    Ok(repaired) => match validate_audit(&transcript, &repaired.audit) {
                        Ok(()) => (
                            repaired.audit,
                            first.latency_ms + repaired.latency_ms,
                            first.cost_usd + repaired.cost_usd,
                            repaired.model,
                        ),
                        Err(err2) => {
                            tracing::warn!(call_id, error = %err2, "repair still invalid");
                            mark_human_review(db, call_id).await?;
                            return Ok(());
                        }
                    },
                    Err(repair_err) => {
                        tracing::warn!(call_id, error = %repair_err, "repair call failed");
                        mark_human_review(db, call_id).await?;
                        return Ok(());
                    }
                }
            }
        };

    persist_success(db, call_id, &transcript, &final_audit, &model_name, latency_ms, cost_usd)
        .await?;
    Ok(())
}

async fn mark_human_review(db: &PgPool, call_id: &str) -> anyhow::Result<()> {
    sqlx::query("UPDATE calls SET status = 'human_review' WHERE call_id = $1")
        .bind(call_id)
        .execute(db)
        .await?;
    Ok(())
}

async fn persist_success(
    db: &PgPool,
    call_id: &str,
    transcript: &Transcript,
    audit: &AuditResult,
    model_name: &str,
    latency_ms: u64,
    cost_usd: f64,
) -> anyhow::Result<()> {
    let result = serde_json::to_value(audit)?;
    sqlx::query(
        r#"
        INSERT INTO audits (call_id, result, model, latency_ms, cost_usd)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (call_id) DO UPDATE
          SET result = EXCLUDED.result,
              model = EXCLUDED.model,
              latency_ms = EXCLUDED.latency_ms,
              cost_usd = EXCLUDED.cost_usd,
              created_at = NOW()
        "#,
    )
    .bind(call_id)
    .bind(result)
    .bind(model_name)
    .bind(latency_ms as i64)
    .bind(cost_usd)
    .execute(db)
    .await?;

    sqlx::query("UPDATE calls SET status = 'completed' WHERE call_id = $1")
        .bind(call_id)
        .execute(db)
        .await?;

    if let Err(err) = clickhouse::insert_audit_facts(transcript, audit).await {
        tracing::error!(call_id, error = %err, "clickhouse insert failed; postgres audit kept");
    }

    tracing::info!(
        call_id,
        latency_ms,
        cost_usd,
        model = model_name,
        "audit completed"
    );
    Ok(())
}
