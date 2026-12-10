use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use chrono::{Duration, Utc};
use lapin::options::BasicPublishOptions;
use lapin::BasicProperties;
use serde::Serialize;
use serde_json::Value;
use shared::{AuditJob, Transcript};
use sqlx::Row;

use crate::auth::{issue_token, AuthUser, Claims, LoginRequest, LoginResponse, Role};
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/metrics", get(metrics))
        .route("/auth/login", post(login))
        .route("/calls", post(upload_calls).get(list_calls))
        .route("/calls/{call_id}", get(get_call))
        .route("/analytics/summary", get(analytics_summary))
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    postgres: bool,
    rabbitmq: bool,
}

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    let postgres = sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.db)
        .await
        .is_ok();
    let rabbitmq = state.mq.create_channel().await.is_ok();
    Json(HealthResponse {
        status: if postgres && rabbitmq {
            "ok"
        } else {
            "degraded"
        },
        postgres,
        rabbitmq,
    })
}

/// Ops metrics from Postgres: processed / failed / human_review counts plus
/// average model latency and cost per completed audit.
async fn metrics(State(state): State<AppState>) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let row = sqlx::query(
        r#"
        SELECT
          COUNT(*) FILTER (WHERE status = 'completed') AS calls_processed,
          COUNT(*) FILTER (WHERE status = 'failed') AS calls_failed,
          COUNT(*) FILTER (WHERE status = 'human_review') AS calls_human_review,
          COUNT(*) FILTER (WHERE status = 'pending') AS calls_pending,
          COUNT(*) FILTER (WHERE status = 'processing') AS calls_processing
        FROM calls
        "#,
    )
    .fetch_one(&state.db)
    .await
    .map_err(internal)?;

    let audit_row = sqlx::query(
        r#"
        SELECT
          AVG(latency_ms)::float8 AS avg_latency_ms,
          AVG(cost_usd)::float8 AS avg_cost_usd,
          COUNT(*)::bigint AS audits_stored
        FROM audits
        "#,
    )
    .fetch_one(&state.db)
    .await
    .map_err(internal)?;

    Ok(Json(serde_json::json!({
        "calls_processed": row.get::<i64, _>("calls_processed"),
        "calls_failed": row.get::<i64, _>("calls_failed"),
        "calls_human_review": row.get::<i64, _>("calls_human_review"),
        "calls_pending": row.get::<i64, _>("calls_pending"),
        "calls_processing": row.get::<i64, _>("calls_processing"),
        "audits_stored": audit_row.get::<i64, _>("audits_stored"),
        "avg_latency_ms": audit_row.get::<Option<f64>, _>("avg_latency_ms"),
        "avg_cost_usd": audit_row.get::<Option<f64>, _>("avg_cost_usd"),
    })))
}

/// Whether a successful INSERT should enqueue an audit job.
/// Used by ingest: `ON CONFLICT DO NOTHING` → rows_affected 0 means duplicate.
pub fn should_enqueue_audit(rows_affected: u64) -> bool {
    rows_affected > 0
}

async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, Json<Value>)> {
    let row = sqlx::query(
        "SELECT username, password_hash, role, agent_id FROM users WHERE username = $1",
    )
    .bind(&body.username)
    .fetch_optional(&state.db)
    .await
    .map_err(internal)?;

    let Some(row) = row else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error":"invalid credentials"})),
        ));
    };

    let hash: String = row.get("password_hash");
    let ok = bcrypt::verify(&body.password, &hash).unwrap_or(false);
    if !ok {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error":"invalid credentials"})),
        ));
    }

    let role_str: String = row.get("role");
    let role = match role_str.as_str() {
        "supervisor" => Role::Supervisor,
        "agent" => Role::Agent,
        _ => Role::Agent,
    };
    let agent_id: Option<String> = row.get("agent_id");
    let exp = (Utc::now() + Duration::hours(12)).timestamp() as usize;
    let claims = Claims {
        sub: row.get("username"),
        role: role.clone(),
        agent_id: agent_id.clone(),
        exp,
    };
    let token = issue_token(&state, claims).map_err(|status| {
        (
            status,
            Json(serde_json::json!({"error":"token issue failed"})),
        )
    })?;
    Ok(Json(LoginResponse {
        token,
        role,
        agent_id,
    }))
}

#[derive(Serialize)]
struct UploadResponse {
    accepted: Vec<String>,
    duplicates: Vec<String>,
}

async fn upload_calls(
    State(state): State<AppState>,
    _user: AuthUser,
    Json(payload): Json<Value>,
) -> Result<Json<UploadResponse>, (StatusCode, Json<Value>)> {
    let transcripts: Vec<Transcript> = if payload.is_array() {
        serde_json::from_value(payload).map_err(bad_request)?
    } else {
        vec![serde_json::from_value(payload).map_err(bad_request)?]
    };

    let mut accepted = Vec::new();
    let mut duplicates = Vec::new();

    for t in transcripts {
        if t.turns.is_empty() {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error":"transcript turns required","call_id": t.call_id})),
            ));
        }

        let inserted = sqlx::query(
            r#"
            INSERT INTO calls (call_id, agent_id, agent_name, started_at, language, transcript, status)
            VALUES ($1, $2, $3, $4, $5, $6, 'pending')
            ON CONFLICT (call_id) DO NOTHING
            "#,
        )
        .bind(&t.call_id)
        .bind(&t.agent_id)
        .bind(&t.agent_name)
        .bind(t.started_at)
        .bind(&t.language)
        .bind(serde_json::to_value(&t).map_err(internal)?)
        .execute(&state.db)
        .await
        .map_err(internal)?
        .rows_affected();

        if !should_enqueue_audit(inserted) {
            duplicates.push(t.call_id);
            continue;
        }

        publish_job(&state, &t.call_id).await.map_err(internal)?;
        accepted.push(t.call_id);
    }

    Ok(Json(UploadResponse {
        accepted,
        duplicates,
    }))
}

async fn publish_job(state: &AppState, call_id: &str) -> anyhow::Result<()> {
    let channel = state.mq.create_channel().await?;
    let job = AuditJob {
        call_id: call_id.to_string(),
    };
    let payload = serde_json::to_vec(&job)?;
    channel
        .basic_publish(
            "",
            &state.audit_queue,
            BasicPublishOptions::default(),
            &payload,
            BasicProperties::default().with_delivery_mode(2),
        )
        .await?
        .await?;
    Ok(())
}

async fn list_calls(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let rows = match user.0.role {
        Role::Supervisor => {
            sqlx::query(
                r#"
                SELECT c.call_id, c.agent_id, c.agent_name, c.started_at, c.language, c.status,
                       a.result AS audit
                FROM calls c
                LEFT JOIN audits a ON a.call_id = c.call_id
                ORDER BY c.started_at DESC
                "#,
            )
            .fetch_all(&state.db)
            .await
            .map_err(internal)?
        }
        Role::Agent => {
            let agent_id = user.0.agent_id.clone().ok_or_else(|| {
                (
                    StatusCode::FORBIDDEN,
                    Json(serde_json::json!({"error":"agent_id missing on token"})),
                )
            })?;
            sqlx::query(
                r#"
                SELECT c.call_id, c.agent_id, c.agent_name, c.started_at, c.language, c.status,
                       a.result AS audit
                FROM calls c
                LEFT JOIN audits a ON a.call_id = c.call_id
                WHERE c.agent_id = $1
                ORDER BY c.started_at DESC
                "#,
            )
            .bind(agent_id)
            .fetch_all(&state.db)
            .await
            .map_err(internal)?
        }
    };

    let calls: Vec<Value> = rows
        .into_iter()
        .map(|row| {
            serde_json::json!({
                "call_id": row.get::<String, _>("call_id"),
                "agent_id": row.get::<String, _>("agent_id"),
                "agent_name": row.get::<String, _>("agent_name"),
                "started_at": row.get::<chrono::DateTime<chrono::FixedOffset>, _>("started_at"),
                "language": row.get::<String, _>("language"),
                "status": row.get::<String, _>("status"),
                "audit": row.get::<Option<Value>, _>("audit"),
            })
        })
        .collect();

    Ok(Json(serde_json::json!({ "calls": calls })))
}

async fn get_call(
    State(state): State<AppState>,
    user: AuthUser,
    Path(call_id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let row = sqlx::query(
        r#"
        SELECT c.call_id, c.agent_id, c.agent_name, c.started_at, c.language, c.status,
               c.transcript, a.result AS audit, a.model, a.latency_ms, a.cost_usd
        FROM calls c
        LEFT JOIN audits a ON a.call_id = c.call_id
        WHERE c.call_id = $1
        "#,
    )
    .bind(&call_id)
    .fetch_optional(&state.db)
    .await
    .map_err(internal)?;

    let Some(row) = row else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error":"not found"})),
        ));
    };

    let agent_id: String = row.get("agent_id");
    if user.0.role == Role::Agent && user.0.agent_id.as_deref() != Some(agent_id.as_str()) {
        return Err((
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({"error":"forbidden"})),
        ));
    }

    Ok(Json(serde_json::json!({
        "call_id": row.get::<String, _>("call_id"),
        "agent_id": agent_id,
        "agent_name": row.get::<String, _>("agent_name"),
        "started_at": row.get::<chrono::DateTime<chrono::FixedOffset>, _>("started_at"),
        "language": row.get::<String, _>("language"),
        "status": row.get::<String, _>("status"),
        "transcript": row.get::<Value, _>("transcript"),
        "audit": row.get::<Option<Value>, _>("audit"),
        "model": row.get::<Option<String>, _>("model"),
        "latency_ms": row.get::<Option<i64>, _>("latency_ms"),
        "cost_usd": row.get::<Option<f64>, _>("cost_usd"),
    })))
}

async fn analytics_summary(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let agent_id = match user.0.role {
        Role::Supervisor => None,
        Role::Agent => Some(user.0.agent_id.clone().ok_or_else(|| {
            (
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({"error":"agent_id missing"})),
            )
        })?),
    };

    // Postgres aggregates for MVP; worker also writes ClickHouse facts for later scale.
    let by_item = sqlx::query(
        r#"
        SELECT kv.key AS checklist_item,
               COUNT(*) FILTER (WHERE kv.value->>'verdict' = 'pass')::float8
                 / NULLIF(COUNT(*), 0) AS pass_rate
        FROM calls c
        JOIN audits a ON a.call_id = c.call_id
        CROSS JOIN LATERAL jsonb_each(a.result) AS kv(key, value)
        WHERE c.status = 'completed'
          AND ($1::text IS NULL OR c.agent_id = $1)
        GROUP BY kv.key
        ORDER BY kv.key
        "#,
    )
    .bind(agent_id.clone())
    .fetch_all(&state.db)
    .await
    .map_err(internal)?;

    let by_agent = sqlx::query(
        r#"
        SELECT c.agent_id,
               COUNT(*) FILTER (WHERE kv.value->>'verdict' = 'pass')::float8
                 / NULLIF(COUNT(*), 0) AS pass_rate
        FROM calls c
        JOIN audits a ON a.call_id = c.call_id
        CROSS JOIN LATERAL jsonb_each(a.result) AS kv(key, value)
        WHERE c.status = 'completed'
          AND ($1::text IS NULL OR c.agent_id = $1)
        GROUP BY c.agent_id
        ORDER BY c.agent_id
        "#,
    )
    .bind(agent_id.clone())
    .fetch_all(&state.db)
    .await
    .map_err(internal)?;

    let by_day = sqlx::query(
        r#"
        SELECT (c.started_at AT TIME ZONE 'UTC')::date AS day,
               COUNT(*) FILTER (WHERE kv.value->>'verdict' = 'pass')::float8
                 / NULLIF(COUNT(*), 0) AS pass_rate
        FROM calls c
        JOIN audits a ON a.call_id = c.call_id
        CROSS JOIN LATERAL jsonb_each(a.result) AS kv(key, value)
        WHERE c.status = 'completed'
          AND ($1::text IS NULL OR c.agent_id = $1)
        GROUP BY day
        ORDER BY day
        "#,
    )
    .bind(agent_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal)?;

    Ok(Json(serde_json::json!({
        "by_item": by_item.iter().map(|row| serde_json::json!({
            "checklist_item": row.get::<String, _>("checklist_item"),
            "pass_rate": row.get::<Option<f64>, _>("pass_rate"),
        })).collect::<Vec<_>>(),
        "by_agent": by_agent.iter().map(|row| serde_json::json!({
            "agent_id": row.get::<String, _>("agent_id"),
            "pass_rate": row.get::<Option<f64>, _>("pass_rate"),
        })).collect::<Vec<_>>(),
        "by_day": by_day.iter().map(|row| serde_json::json!({
            "day": row.get::<chrono::NaiveDate, _>("day"),
            "pass_rate": row.get::<Option<f64>, _>("pass_rate"),
        })).collect::<Vec<_>>(),
        "source": "postgres"
    })))
}

fn bad_request(err: impl ToString) -> (StatusCode, Json<Value>) {
    (
        StatusCode::BAD_REQUEST,
        Json(serde_json::json!({"error": err.to_string()})),
    )
}

fn internal(err: impl ToString) -> (StatusCode, Json<Value>) {
    tracing::error!(error = %err.to_string(), "internal error");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(serde_json::json!({"error":"internal error"})),
    )
}

#[cfg(test)]
mod tests {
    use super::should_enqueue_audit;

    #[test]
    fn enqueue_only_on_first_insert() {
        assert!(should_enqueue_audit(1));
        assert!(!should_enqueue_audit(0));
    }
}
