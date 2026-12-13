use anyhow::Context;
use chrono::{DateTime, Utc};
use shared::{validate_audit, AuditResult, Transcript};
use sqlx::PgPool;
use sqlx::Row;

use crate::guard::{self, ModelPayload};
use crate::model::ModelError;
use crate::retry::{decide_outage, OutageDecision};
use crate::{clickhouse, model};

pub const PROMPT_VERSION: &str = "system-v2";

/// Score a transcript in-memory (used by `evals`). Returns validated audit or error.
pub async fn score_only(
    transcript: &Transcript,
) -> anyhow::Result<(AuditResult, u64, f64, String)> {
    let payload = match guard::model_payload(transcript) {
        ModelPayload::OverLimit => {
            anyhow::bail!("call exceeds the 8000 token request limit")
        }
        ModelPayload::Ready(payload) => payload,
    };
    let first = model::score_transcript(&payload).await?;
    let (audit, latency_ms, cost_usd, model_name) = match validate_audit(transcript, &first.audit) {
        Ok(()) => (first.audit, first.latency_ms, first.cost_usd, first.model),
        Err(err) => {
            if guard::repair_exceeds_limit(&payload, &first.raw, &err.to_string()) {
                anyhow::bail!("call exceeds the 8000 token request limit");
            }
            let repaired = model::repair_audit(&payload, &first.raw, &err.to_string()).await?;
            validate_audit(transcript, &repaired.audit)
                .map_err(|e| anyhow::anyhow!("invalid after repair: {e}"))?;
            (
                repaired.audit,
                first.latency_ms + repaired.latency_ms,
                first.cost_usd + repaired.cost_usd,
                repaired.model,
            )
        }
    };
    let audit = guard::redact_audit(&audit);
    if guard::injected_all_pass(transcript, &audit) {
        anyhow::bail!("transcript instructs the auditor and every item was marked pass");
    }
    Ok((audit, latency_ms, cost_usd, model_name))
}

struct Claim {
    attempt_count: i32,
    first_outage_at: Option<DateTime<Utc>>,
}

pub async fn process_call(db: &PgPool, call_id: &str) -> anyhow::Result<()> {
    let Some(claim) = claim_call(db, call_id).await? else {
        tracing::info!(
            call_id,
            "skip audit; call is not due or already has an audit"
        );
        return Ok(());
    };

    let transcript_json: serde_json::Value =
        sqlx::query_scalar("SELECT transcript FROM calls WHERE call_id = $1")
            .bind(call_id)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| anyhow::anyhow!("call not found"))?;

    let transcript: Transcript =
        serde_json::from_value(transcript_json).context("decode transcript")?;

    let payload = match guard::model_payload(&transcript) {
        ModelPayload::OverLimit => {
            mark_human_review(db, call_id, "call exceeds the 8000 token request limit").await?;
            return Ok(());
        }
        ModelPayload::Ready(payload) => payload,
    };

    let outcome = match model::score_transcript(&payload).await {
        Ok(first) => match validate_audit(&transcript, &first.audit) {
            Ok(()) => first,
            Err(err) => {
                tracing::warn!(call_id, error = %err, "schema validation failed; repairing");
                match repair_once(
                    db,
                    call_id,
                    &claim,
                    &payload,
                    &transcript,
                    PriorAttempt::from_outcome(&first),
                    &err.to_string(),
                )
                .await?
                {
                    Some(repaired) => repaired,
                    None => return Ok(()),
                }
            }
        },
        Err(ModelError::InvalidOutput(reason)) => {
            tracing::warn!(call_id, "model output invalid; repairing");
            match repair_once(
                db,
                call_id,
                &claim,
                &payload,
                &transcript,
                PriorAttempt::empty(),
                &reason,
            )
            .await?
            {
                Some(repaired) => repaired,
                None => return Ok(()),
            }
        }
        Err(err) => return finish_model_error(db, call_id, &claim, err).await,
    };

    let audit = guard::redact_audit(&outcome.audit);
    if guard::injected_all_pass(&transcript, &audit) {
        mark_human_review(
            db,
            call_id,
            "transcript instructs the auditor and every item was marked pass",
        )
        .await?;
        return Ok(());
    }

    persist_success(
        db,
        call_id,
        &transcript,
        &StoredAudit {
            audit: &audit,
            model: &outcome.model,
            latency_ms: outcome.latency_ms,
            cost_usd: outcome.cost_usd,
            prompt_tokens: outcome.prompt_tokens,
            completion_tokens: outcome.completion_tokens,
        },
    )
    .await?;
    Ok(())
}

struct PriorAttempt<'a> {
    raw: &'a str,
    latency_ms: u64,
    cost_usd: f64,
    prompt_tokens: u64,
    completion_tokens: u64,
}

impl<'a> PriorAttempt<'a> {
    fn from_outcome(outcome: &'a model::ModelOutcome) -> Self {
        Self {
            raw: &outcome.raw,
            latency_ms: outcome.latency_ms,
            cost_usd: outcome.cost_usd,
            prompt_tokens: outcome.prompt_tokens,
            completion_tokens: outcome.completion_tokens,
        }
    }

    fn empty() -> Self {
        Self {
            raw: "",
            latency_ms: 0,
            cost_usd: 0.0,
            prompt_tokens: 0,
            completion_tokens: 0,
        }
    }
}

async fn repair_once(
    db: &PgPool,
    call_id: &str,
    claim: &Claim,
    payload: &Transcript,
    transcript: &Transcript,
    prior: PriorAttempt<'_>,
    error: &str,
) -> anyhow::Result<Option<model::ModelOutcome>> {
    if guard::repair_exceeds_limit(payload, prior.raw, error) {
        mark_human_review(db, call_id, "call exceeds the 8000 token request limit").await?;
        return Ok(None);
    }
    match model::repair_audit(payload, prior.raw, error).await {
        Ok(repaired) => match validate_audit(transcript, &repaired.audit) {
            Ok(()) => Ok(Some(model::ModelOutcome {
                latency_ms: prior.latency_ms + repaired.latency_ms,
                cost_usd: prior.cost_usd + repaired.cost_usd,
                prompt_tokens: prior.prompt_tokens + repaired.prompt_tokens,
                completion_tokens: prior.completion_tokens + repaired.completion_tokens,
                ..repaired
            })),
            Err(err2) => {
                mark_human_review(db, call_id, &format!("schema invalid after repair: {err2}"))
                    .await?;
                Ok(None)
            }
        },
        Err(err) => {
            finish_model_error(db, call_id, claim, err).await?;
            Ok(None)
        }
    }
}

async fn claim_call(db: &PgPool, call_id: &str) -> anyhow::Result<Option<Claim>> {
    let row = sqlx::query(
        r#"
        UPDATE calls
        SET status = 'processing',
            processing_started_at = NOW(),
            review_reason = NULL
        WHERE call_id = $1
          AND NOT EXISTS (SELECT 1 FROM audits a WHERE a.call_id = calls.call_id)
          AND (
            (status = 'pending' AND (next_attempt_at IS NULL OR next_attempt_at <= NOW()))
            OR (
              status = 'processing'
              AND (
                processing_started_at IS NULL
                OR processing_started_at <= NOW() - INTERVAL '3 minutes'
              )
            )
          )
        RETURNING attempt_count, first_outage_at
        "#,
    )
    .bind(call_id)
    .fetch_optional(db)
    .await?;
    Ok(row.map(|row| Claim {
        attempt_count: row.get("attempt_count"),
        first_outage_at: row.get("first_outage_at"),
    }))
}

async fn finish_model_error(
    db: &PgPool,
    call_id: &str,
    claim: &Claim,
    err: ModelError,
) -> anyhow::Result<()> {
    match err {
        ModelError::Outage(reason) => schedule_outage(db, call_id, claim, &reason).await,
        ModelError::Rejected(reason) | ModelError::InvalidOutput(reason) => {
            mark_human_review(db, call_id, &reason).await
        }
    }
}

async fn schedule_outage(
    db: &PgPool,
    call_id: &str,
    claim: &Claim,
    reason: &str,
) -> anyhow::Result<()> {
    let now = Utc::now();
    let first = claim.first_outage_at.unwrap_or(now);
    let decision = decide_outage(first, now, claim.attempt_count);
    let reason = guard::redact_text(reason);
    let reason: String = reason.chars().take(500).collect();
    match decision {
        OutageDecision::GiveUp => {
            tracing::warn!(call_id, "model outage exceeded two hours");
            sqlx::query(
                r#"
                UPDATE calls
                SET status = 'failed',
                    review_reason = $2,
                    next_attempt_at = NULL,
                    processing_started_at = NULL,
                    first_outage_at = $3,
                    attempt_count = attempt_count + 1
                WHERE call_id = $1
                "#,
            )
            .bind(call_id)
            .bind(format!("model outage exceeded two hours: {reason}"))
            .bind(first)
            .execute(db)
            .await?;
        }
        OutageDecision::Wait { delay } => {
            let next =
                now + chrono::Duration::from_std(delay).unwrap_or(chrono::Duration::seconds(30));
            tracing::warn!(
                call_id,
                wait_secs = delay.as_secs(),
                "model outage; call stays pending"
            );
            sqlx::query(
                r#"
                UPDATE calls
                SET status = 'pending',
                    review_reason = $2,
                    next_attempt_at = $3,
                    processing_started_at = NULL,
                    first_outage_at = $4,
                    attempt_count = attempt_count + 1
                WHERE call_id = $1
                "#,
            )
            .bind(call_id)
            .bind(format!("model outage: {reason}"))
            .bind(next)
            .bind(first)
            .execute(db)
            .await?;
        }
    }
    Ok(())
}

/// A worker that dies mid-call leaves `processing`. Put those rows back on the wait list.
pub async fn reclaim_stale_processing(db: &PgPool) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE calls
        SET status = 'pending',
            next_attempt_at = NOW(),
            processing_started_at = NULL
        WHERE status = 'processing'
          AND processing_started_at IS NOT NULL
          AND processing_started_at <= NOW() - INTERVAL '3 minutes'
          AND NOT EXISTS (SELECT 1 FROM audits a WHERE a.call_id = calls.call_id)
        "#,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Call ids whose outage wait has elapsed. The API already published first attempts.
pub async fn due_call_ids(db: &PgPool) -> anyhow::Result<Vec<String>> {
    let rows = sqlx::query(
        r#"
        SELECT call_id
        FROM calls
        WHERE status = 'pending'
          AND next_attempt_at IS NOT NULL
          AND next_attempt_at <= NOW()
        ORDER BY next_attempt_at
        LIMIT 20
        "#,
    )
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(|row| row.get("call_id")).collect())
}

async fn mark_human_review(db: &PgPool, call_id: &str, reason: &str) -> anyhow::Result<()> {
    let reason = guard::redact_text(reason);
    let reason: String = reason.chars().take(500).collect();
    sqlx::query(
        r#"
        UPDATE calls
        SET status = 'human_review',
            review_reason = $2,
            next_attempt_at = NULL,
            processing_started_at = NULL
        WHERE call_id = $1
        "#,
    )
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

    sqlx::query(
        r#"
        UPDATE calls
        SET status = 'completed',
            next_attempt_at = NULL,
            processing_started_at = NULL,
            review_reason = NULL
        WHERE call_id = $1
        "#,
    )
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
