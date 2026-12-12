use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use shared::{content_hash, validate_call, Call};

use crate::auth::{self, AuthUser};
use crate::queue;
use crate::repo::{self, AuditStatus};
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct LoginBody {
    pub username: String,
    pub password: String,
}

pub async fn login(State(state): State<AppState>, Json(body): Json<LoginBody>) -> Response {
    let row: Option<(uuid::Uuid, String, String, Option<String>)> = match sqlx::query_as(
        "SELECT id, password_hash, role, agent_id FROM users WHERE username = $1",
    )
    .bind(body.username.trim())
    .fetch_optional(&state.pool)
    .await
    {
        Ok(row) => row,
        Err(_) => return auth::unauthorized(),
    };
    let Some((user_id, password_hash, role, agent_id)) = row else {
        return auth::unauthorized();
    };
    if !auth::password_matches(&body.password, &password_hash) {
        return auth::unauthorized();
    }
    let token = uuid::Uuid::new_v4().to_string();
    let session_hash = auth::token_hash(&token);
    if sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, expires_at) VALUES ($1, $2, now() + interval '12 hours')",
    )
    .bind(&session_hash)
    .bind(user_id)
    .execute(&state.pool)
    .await
    .is_err()
    {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "login failed" })),
        )
            .into_response();
    }
    let permissions = auth::permissions_for(&state.pool, &role)
        .await
        .unwrap_or_default();
    (
        StatusCode::OK,
        Json(json!({
            "token": token,
            "username": body.username.trim(),
            "role": role,
            "agent_id": agent_id,
            "permissions": permissions,
        })),
    )
        .into_response()
}

pub async fn logout(State(state): State<AppState>, user: AuthUser) -> StatusCode {
    let _ = sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
        .bind(&user.session_hash)
        .execute(&state.pool)
        .await;
    StatusCode::NO_CONTENT
}

#[derive(Debug, Deserialize)]
pub struct Page {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

pub async fn me(user: AuthUser) -> Json<Value> {
    Json(json!({
        "username": user.username,
        "role": user.role.as_str(),
        "agent_id": user.agent_id,
        "permissions": user.permissions,
    }))
}

pub async fn upload(State(state): State<AppState>, user: AuthUser, body: Bytes) -> Response {
    if !user.allows("calls.upload") {
        return auth::forbidden();
    }
    let parsed: Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(_) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "error": "body must be a call or an array of calls" })),
            )
                .into_response();
        }
    };

    let single = parsed.is_object();
    let items = match parsed {
        Value::Object(_) => vec![parsed],
        Value::Array(items) if items.len() > 50 => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "error": "batch upload is limited to 50 calls" })),
            )
                .into_response();
        }
        Value::Array(items) => items,
        _ => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "error": "body must be a call or an array of calls" })),
            )
                .into_response();
        }
    };

    let mut results = Vec::new();
    let mut single_status = StatusCode::ACCEPTED;

    for item in items {
        match accept_one(&state, &user, item).await {
            Ok(outcome) => {
                if single {
                    single_status = outcome.status;
                }
                results.push(outcome.body);
            }
            Err(err) => {
                tracing::error!(error = %err, "upload failed");
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": "upload failed" })),
                )
                    .into_response();
            }
        }
    }

    if single {
        if let Some(body) = results.into_iter().next() {
            return (single_status, Json(body)).into_response();
        }
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "body must be a call or an array of calls" })),
        )
            .into_response();
    }

    (StatusCode::ACCEPTED, Json(json!({ "results": results }))).into_response()
}

struct Outcome {
    status: StatusCode,
    body: Value,
}

async fn accept_one(state: &AppState, user: &AuthUser, item: Value) -> anyhow::Result<Outcome> {
    let call_id = item
        .get("call_id")
        .and_then(|value| value.as_str())
        .map(str::to_string);
    let agent_id = item.get("agent_id").and_then(|value| value.as_str());
    if !user.can_upload_for(agent_id) {
        return Ok(Outcome {
            status: StatusCode::FORBIDDEN,
            body: json!({ "call_id": call_id, "status": "forbidden", "error": "forbidden" }),
        });
    }

    let call: Call = match serde_json::from_value(item.clone()) {
        Ok(call) => call,
        Err(err) => {
            let reason = format!("transcript could not be parsed: {err}");
            repo::insert_held_call(&state.pool, call_id.as_deref(), &reason, item).await?;
            return Ok(Outcome {
                status: StatusCode::ACCEPTED,
                body: json!({ "call_id": call_id, "status": "held", "reason": reason }),
            });
        }
    };

    if let Err(errors) = validate_call(&call) {
        let reason = errors
            .iter()
            .map(|error| format!("{}: {}", error.field, error.message))
            .collect::<Vec<_>>()
            .join("; ");
        repo::insert_held_call(&state.pool, Some(&call.call_id), &reason, item).await?;
        return Ok(Outcome {
            status: StatusCode::ACCEPTED,
            body: json!({ "call_id": call.call_id, "status": "held", "reason": reason }),
        });
    }

    let hash = content_hash(&call)?;
    if let Some(existing) = repo::find_call_by_call_id(&state.pool, &call.call_id).await? {
        return existing_call_outcome(user, &state.pool, &call.call_id, &hash, &existing).await;
    }

    match repo::insert_call(&state.pool, &call, &hash).await {
        Ok(_) => {}
        Err(err) if repo::is_unique_violation(&err) => {
            if let Some(existing) = repo::find_call_by_call_id(&state.pool, &call.call_id).await? {
                return existing_call_outcome(
                    user,
                    &state.pool,
                    &call.call_id,
                    &hash,
                    &existing,
                )
                .await;
            }
            return Err(err);
        }
        Err(err) => return Err(err),
    }

    let audit = match repo::insert_audit(&state.pool, &call.call_id, AuditStatus::Queued).await {
        Ok(audit) => audit,
        Err(err) if repo::is_unique_violation(&err) => {
            let audit = repo::find_audit_by_call_id(&state.pool, &call.call_id).await?;
            return Ok(Outcome {
                status: StatusCode::OK,
                body: json!({
                    "call_id": call.call_id,
                    "status": "duplicate",
                    "audit_id": audit.map(|row| row.id),
                }),
            });
        }
        Err(err) => return Err(err),
    };
    if let Err(err) = queue::publish_job(&state.redis, audit.id).await {
        tracing::error!(error = %err, "job publish failed");
    }

    Ok(Outcome {
        status: StatusCode::ACCEPTED,
        body: json!({
            "call_id": call.call_id,
            "status": "queued",
            "audit_id": audit.id,
        }),
    })
}

async fn existing_call_outcome(
    user: &AuthUser,
    pool: &sqlx::PgPool,
    call_id: &str,
    hash: &str,
    existing: &repo::CallRow,
) -> anyhow::Result<Outcome> {
    if !user.can_see(&existing.agent_id) {
        return Ok(Outcome {
            status: StatusCode::FORBIDDEN,
            body: json!({ "call_id": call_id, "status": "forbidden", "error": "forbidden" }),
        });
    }
    if existing.content_hash == hash {
        let audit = repo::find_audit_by_call_id(pool, call_id).await?;
        return Ok(Outcome {
            status: StatusCode::OK,
            body: json!({
                "call_id": call_id,
                "status": "duplicate",
                "audit_id": audit.map(|row| row.id),
            }),
        });
    }
    Ok(Outcome {
        status: StatusCode::CONFLICT,
        body: json!({
            "call_id": call_id,
            "status": "conflict",
            "error": "call_id already exists with different content",
        }),
    })
}

pub async fn list_calls(
    State(state): State<AppState>,
    user: AuthUser,
    Query(page): Query<Page>,
) -> Result<Json<Value>, Response> {
    if !user.can_read_calls() {
        return Err(auth::forbidden());
    }
    if user.sees_no_calls() {
        let page_no = page.page.unwrap_or(1).max(1);
        let page_size = page.page_size.unwrap_or(20).clamp(1, 100);
        return Ok(Json(
            json!({ "page": page_no, "page_size": page_size, "calls": [] }),
        ));
    }
    let page_no = page.page.unwrap_or(1).max(1);
    let page_size = page.page_size.unwrap_or(20).clamp(1, 100);
    let offset = (page_no - 1) * page_size;
    let rows = repo::list_calls(&state.pool, user.agent_filter(), page_size, offset)
        .await
        .map_err(internal)?;
    Ok(Json(
        json!({ "page": page_no, "page_size": page_size, "calls": rows }),
    ))
}

pub async fn get_call(
    State(state): State<AppState>,
    user: AuthUser,
    Path(call_id): Path<String>,
) -> Result<Json<Value>, Response> {
    if !user.can_read_calls() {
        return Err(auth::forbidden());
    }
    if user.sees_no_calls() {
        return Err((StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response());
    }
    let Some(call) = repo::find_call_by_call_id(&state.pool, &call_id)
        .await
        .map_err(internal)?
    else {
        return Err((StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response());
    };
    if !user.can_see(&call.agent_id) {
        return Err((StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response());
    }
    let audit = repo::find_audit_by_call_id(&state.pool, &call_id)
        .await
        .map_err(internal)?;
    let items = if let Some(audit) = &audit {
        repo::list_audit_items(&state.pool, audit.id)
            .await
            .map_err(internal)?
    } else {
        Vec::new()
    };
    Ok(Json(json!({
        "call_id": call.call_id,
        "agent_id": call.agent_id,
        "started_at": call.started_at,
        "language": call.language,
        "transcript": call.transcript,
        "audit": audit.map(|row| json!({
            "id": row.id,
            "status": row.status.as_str(),
            "model": row.model,
            "policy_version": row.policy_version,
            "items": items,
        })),
    })))
}

pub async fn metrics(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, Response> {
    if !user.allows("metrics.read") {
        return Err(auth::forbidden());
    }
    if user.sees_no_calls() {
        return Ok(Json(json!({
            "done": 0,
            "needs_review": 0,
            "failed": 0,
            "held": 0,
            "avg_latency_ms": null,
            "avg_cost_usd": null,
        })));
    }
    let row = repo::metrics(&state.pool, user.agent_filter())
        .await
        .map_err(internal)?;
    Ok(Json(json!(row)))
}

pub async fn stats_items(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, Response> {
    if !user.allows("stats.read") {
        return Err(auth::forbidden());
    }
    if user.sees_no_calls() {
        return Ok(Json(json!({ "items": [] })));
    }
    let rows = repo::pass_rate_by_item(&state.pool, user.agent_filter())
        .await
        .map_err(internal)?;
    Ok(Json(json!({ "items": rows })))
}

pub async fn stats_agents(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, Response> {
    if !user.allows("stats.read") {
        return Err(auth::forbidden());
    }
    if user.sees_no_calls() {
        return Ok(Json(json!({ "agents": [] })));
    }
    let rows = repo::pass_rate_by_agent(&state.pool, user.agent_filter())
        .await
        .map_err(internal)?;
    Ok(Json(json!({ "agents": rows })))
}

pub async fn stats_days(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, Response> {
    if !user.allows("stats.read") {
        return Err(auth::forbidden());
    }
    if user.sees_no_calls() {
        return Ok(Json(json!({ "days": [] })));
    }
    let rows = repo::pass_rate_by_day(&state.pool, user.agent_filter())
        .await
        .map_err(internal)?;
    Ok(Json(json!({ "days": rows })))
}

fn internal(err: anyhow::Error) -> Response {
    tracing::error!(error = %err, "request failed");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({ "error": "request failed" })),
    )
        .into_response()
}
