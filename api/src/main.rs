mod auth;
mod db;
mod queue;
#[allow(dead_code)]
mod repo;
mod routes;

use std::time::Duration;

use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderValue, Method};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower_http::cors::{AllowOrigin, CorsLayer};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub redis: redis::Client,
}

fn app(state: Option<AppState>) -> Router {
    let router = Router::new().route("/health", get(health));
    let router = if let Some(state) = state {
        router.merge(
            Router::new()
                .route("/login", post(routes::login))
                .route("/logout", post(routes::logout))
                .route("/me", get(routes::me))
                .route("/calls", post(routes::upload).get(routes::list_calls))
                .route("/calls/{id}", get(routes::get_call))
                .route("/stats/items", get(routes::stats_items))
                .route("/stats/agents", get(routes::stats_agents))
                .route("/stats/days", get(routes::stats_days))
                .route("/metrics", get(routes::metrics))
                .route("/openapi.json", get(openapi))
                .route("/docs", get(docs))
                .with_state(state)
                .layer(DefaultBodyLimit::max(2 * 1024 * 1024)),
        )
    } else {
        router
    };

    let origin = std::env::var("WEB_ORIGIN").unwrap_or_else(|_| "http://127.0.0.1:5173".into());
    let mut origins = vec![HeaderValue::from_str(&origin)
        .unwrap_or_else(|_| HeaderValue::from_static("http://127.0.0.1:5173"))];
    let counterpart = if origin.contains("://127.0.0.1") {
        origin.replacen("://127.0.0.1", "://localhost", 1)
    } else if origin.contains("://localhost") {
        origin.replacen("://localhost", "://127.0.0.1", 1)
    } else {
        String::new()
    };
    if let Ok(value) = HeaderValue::from_str(&counterpart) {
        if !counterpart.is_empty() && !origins.contains(&value) {
            origins.push(value);
        }
    }
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([
            axum::http::header::AUTHORIZATION,
            axum::http::header::CONTENT_TYPE,
        ]);
    router.layer(cors)
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

async fn docs() -> axum::response::Html<&'static str> {
    axum::response::Html(
        "<!doctype html><html><head><title>Call Audit API</title></head><body><h1>Call Audit API</h1><p>Spec: <a href=\"/openapi.json\">/openapi.json</a></p><pre id=\"spec\">Loading</pre><script>fetch('/openapi.json').then(r => r.json()).then(spec => { document.getElementById('spec').textContent = JSON.stringify(spec, null, 2); });</script></body></html>",
    )
}

async fn openapi() -> Json<Value> {
    Json(json!({
        "openapi": "3.0.3",
        "info": { "title": "Call Audit API", "version": "0.1.0" },
        "paths": {
            "/health": { "get": { "responses": { "200": { "description": "ok" } } } },
            "/login": { "post": { "responses": { "200": { "description": "session" }, "401": { "description": "unauthorized" } } } },
            "/logout": { "post": { "responses": { "204": { "description": "signed out" }, "401": { "description": "unauthorized" } } } },
            "/me": { "get": { "responses": { "200": { "description": "role and permissions" }, "401": { "description": "unauthorized" } } } },
            "/calls": {
                "post": { "responses": { "200": { "description": "duplicate" }, "202": { "description": "accepted" }, "409": { "description": "conflict" }, "422": { "description": "malformed" } } },
                "get": { "responses": { "200": { "description": "list" }, "401": { "description": "unauthorized" } } }
            },
            "/calls/{id}": { "get": { "responses": { "200": { "description": "detail" }, "404": { "description": "missing" } } } },
            "/stats/items": { "get": { "responses": { "200": { "description": "pass rate by item" } } } },
            "/stats/agents": { "get": { "responses": { "200": { "description": "pass rate by agent" } } } },
            "/stats/days": { "get": { "responses": { "200": { "description": "pass rate by day" } } } },
            "/metrics": { "get": { "responses": { "200": { "description": "counts, latency and cost" }, "401": { "description": "unauthorized" } } } }
        }
    }))
}

async fn sweep(state: AppState) {
    loop {
        tokio::time::sleep(Duration::from_secs(60)).await;
        if let Err(err) = repo::purge_expired_sessions(&state.pool).await {
            tracing::error!(error = %err, "session purge failed");
        }
        match repo::stale_queued_audits(&state.pool).await {
            Ok(ids) => {
                for id in ids {
                    if let Err(err) = queue::publish_job(&state.redis, id).await {
                        tracing::error!(error = %err, "sweeper publish failed");
                    }
                }
            }
            Err(err) => tracing::error!(error = %err, "sweeper query failed"),
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().json().with_target(false).init();
    let _ = dotenvy::dotenv();

    let state = if let Ok(url) = std::env::var("DATABASE_URL") {
        if url.is_empty() {
            None
        } else {
            let pool = db::connect(&url).await?;
            db::migrate(&pool).await?;
            auth::ensure_users(&pool).await?;
            tracing::info!("database migrations applied");
            let redis_url = std::env::var("REDIS_URL").unwrap_or_default();
            let redis = queue::connect(&redis_url).await?;
            if let Err(err) = queue::ensure_group(&redis).await {
                tracing::error!(error = %err, "redis group setup failed");
            }
            let state = AppState { pool, redis };
            tokio::spawn(sweep(state.clone()));
            Some(state)
        }
    } else {
        None
    };

    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let addr = format!("{host}:{port}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "listening");
    axum::serve(listener, app(state)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn state() -> Option<AppState> {
        let _ = dotenvy::dotenv();
        let url = std::env::var("DATABASE_URL")
            .ok()
            .filter(|u| !u.is_empty())?;
        let redis_url = std::env::var("REDIS_URL").ok().filter(|u| !u.is_empty())?;
        let pool = db::connect(&url).await.expect("connect");
        db::migrate(&pool).await.expect("migrate");
        auth::ensure_users(&pool).await.expect("seed users");
        let redis = queue::connect(&redis_url).await.expect("redis");
        let _ = queue::ensure_group(&redis).await;
        Some(AppState { pool, redis })
    }

    async fn session(state: &AppState, agent: bool) -> String {
        let username = if agent {
            std::env::var("AUTH_AGENT_USERNAME").unwrap_or_else(|_| "agent".into())
        } else {
            std::env::var("AUTH_SUPERVISOR_USERNAME").unwrap_or_else(|_| "supervisor".into())
        };
        let password = if agent {
            std::env::var("AUTH_AGENT_PASSWORD").unwrap_or_default()
        } else {
            std::env::var("AUTH_SUPERVISOR_PASSWORD").unwrap_or_default()
        };
        let body = json!({ "username": username, "password": password }).to_string();
        let (status, value) = send(
            app(Some(state.clone())),
            "POST",
            "/login",
            None,
            Body::from(body),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        value["token"].as_str().unwrap().to_string()
    }

    async fn send(
        app: Router,
        method: &str,
        uri: &str,
        token: Option<&str>,
        body: Body,
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(token) = token {
            builder = builder.header("authorization", format!("Bearer {token}"));
        }
        if method == "POST" {
            builder = builder.header("content-type", "application/json");
        }
        let response = app.oneshot(builder.body(body).unwrap()).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let value = serde_json::from_slice(&bytes).unwrap_or(json!({}));
        (status, value)
    }

    fn sample(call_id: &str, agent_id: &str) -> String {
        format!(
            r#"{{
              "call_id": "{call_id}",
              "agent_id": "{agent_id}",
              "agent_name": "Farhana",
              "started_at": "2026-11-20T09:05:00+06:00",
              "language": "en",
              "turns": [
                {{"n": 1, "speaker": "agent", "text": "Hello from Tarango Net."}},
                {{"n": 2, "speaker": "customer", "text": "Hi."}}
              ]
            }}"#
        )
    }

    #[tokio::test]
    async fn health_returns_ok() {
        let response = app(None)
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn migrations_apply_on_local_db() {
        let _ = dotenvy::dotenv();
        let url = match std::env::var("DATABASE_URL") {
            Ok(url) if !url.is_empty() => url,
            _ => {
                eprintln!("skip: DATABASE_URL not set");
                return;
            }
        };
        let pool = db::connect(&url).await.expect("connect");
        db::migrate(&pool).await.expect("migrate");
    }

    #[tokio::test]
    async fn login_rejects_a_wrong_password() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let username =
            std::env::var("AUTH_SUPERVISOR_USERNAME").unwrap_or_else(|_| "supervisor".into());
        let body = json!({ "username": username, "password": "wrong-password" }).to_string();
        let (status, _) = send(app(Some(state)), "POST", "/login", None, Body::from(body)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn login_returns_role_and_permissions() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let (status, body) =
            send(app(Some(state)), "GET", "/me", Some(&token), Body::empty()).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["role"], "supervisor");
        let permissions = body["permissions"].as_array().unwrap();
        assert!(permissions.iter().any(|item| item == "calls.read_all"));
    }

    #[tokio::test]
    async fn upload_requires_token() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let (status, _) = send(
            app(Some(state)),
            "POST",
            "/calls",
            None,
            Body::from(sample("T-auth", "A-01")),
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn upload_accepts_and_repeats() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let call_id = format!("T-{}", uuid::Uuid::new_v4());
        let body = sample(&call_id, "A-01");
        let (status, first) = send(
            app(Some(state.clone())),
            "POST",
            "/calls",
            Some(&token),
            Body::from(body.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        assert_eq!(first["status"], "queued");

        let (status, second) = send(
            app(Some(state.clone())),
            "POST",
            "/calls",
            Some(&token),
            Body::from(body),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(second["status"], "duplicate");
        assert_eq!(first["audit_id"], second["audit_id"]);
    }

    #[tokio::test]
    async fn upload_conflict_on_changed_content() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let call_id = format!("T-{}", uuid::Uuid::new_v4());
        let body = sample(&call_id, "A-01");
        let _ = send(
            app(Some(state.clone())),
            "POST",
            "/calls",
            Some(&token),
            Body::from(body),
        )
        .await;
        let changed = sample(&call_id, "A-01").replace("Hi.", "Hi there.");
        let (status, _) = send(
            app(Some(state)),
            "POST",
            "/calls",
            Some(&token),
            Body::from(changed),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn upload_holds_bad_speaker() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let call_id = format!("T-{}", uuid::Uuid::new_v4());
        let body = sample(&call_id, "A-01").replace("\"customer\"", "\"ivr\"");
        let (status, value) = send(
            app(Some(state)),
            "POST",
            "/calls",
            Some(&token),
            Body::from(body),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        assert_eq!(value["status"], "held");
    }

    #[tokio::test]
    async fn malformed_body_is_422() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let (status, _) = send(
            app(Some(state)),
            "POST",
            "/calls",
            Some(&token),
            Body::from("\"nope\""),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn upload_holds_missing_turns() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let call_id = format!("T-{}", uuid::Uuid::new_v4());
        let body = format!(
            r#"{{
              "call_id": "{call_id}",
              "agent_id": "A-01",
              "agent_name": "Farhana",
              "started_at": "2026-11-20T09:05:00+06:00",
              "language": "en",
              "turns": []
            }}"#
        );
        let (status, value) = send(
            app(Some(state)),
            "POST",
            "/calls",
            Some(&token),
            Body::from(body),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        assert_eq!(value["status"], "held");
        assert!(!value["reason"].as_str().unwrap_or("").is_empty());
    }

    #[tokio::test]
    async fn upload_holds_duplicate_turn_numbers() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let call_id = format!("T-{}", uuid::Uuid::new_v4());
        let body = format!(
            r#"{{
              "call_id": "{call_id}",
              "agent_id": "A-01",
              "agent_name": "Farhana",
              "started_at": "2026-11-20T09:05:00+06:00",
              "language": "en",
              "turns": [
                {{"n": 1, "speaker": "agent", "text": "Hello from Tarango Net."}},
                {{"n": 1, "speaker": "customer", "text": "Hi."}}
              ]
            }}"#
        );
        let (status, value) = send(
            app(Some(state)),
            "POST",
            "/calls",
            Some(&token),
            Body::from(body),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        assert_eq!(value["status"], "held");
    }

    #[tokio::test]
    async fn upload_accepts_export_shaped_call() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let call_id = format!("T-{}", uuid::Uuid::new_v4());
        let body = format!(
            r#"{{
              "call_id": "{call_id}",
              "agent_id": "A-01",
              "agent_name": "Farhana",
              "customer_id": "TN-48213",
              "started_at": "2026-11-27T09:12:00+06:00",
              "language": "en",
              "note": "Line fault.",
              "turns": [
                {{"n": 1, "speaker": "agent", "text": "Thank you for calling Tarango Net. This is Farhana."}},
                {{"n": 2, "speaker": "customer", "text": "My internet is down."}}
              ]
            }}"#
        );
        let (status, value) = send(
            app(Some(state)),
            "POST",
            "/calls",
            Some(&token),
            Body::from(body),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        assert_eq!(value["status"], "queued");
    }

    #[tokio::test]
    async fn repeated_sample_upload_keeps_the_same_audit() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let raw = std::fs::read_to_string(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/sample-calls.json"),
        )
        .expect("read sample calls");
        let mut calls: Value = serde_json::from_str(&raw).expect("parse sample calls");
        let suffix = uuid::Uuid::new_v4().to_string();
        if let Some(items) = calls.as_array_mut() {
            for item in items {
                if let Some(id) = item.get("call_id").and_then(|value| value.as_str()) {
                    item["call_id"] = json!(format!("{id}-{suffix}"));
                }
            }
        }
        let body = calls.to_string();
        let (status, first) = send(
            app(Some(state.clone())),
            "POST",
            "/calls",
            Some(&token),
            Body::from(body.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        let (status, second) = send(
            app(Some(state)),
            "POST",
            "/calls",
            Some(&token),
            Body::from(body),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        let first_ids: Vec<_> = first["results"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["audit_id"].clone())
            .collect();
        let second_rows = second["results"].as_array().unwrap();
        assert_eq!(first_ids.len(), second_rows.len());
        for (index, row) in second_rows.iter().enumerate() {
            assert_eq!(row["status"], "duplicate");
            assert_eq!(row["audit_id"], first_ids[index]);
        }
    }

    #[tokio::test]
    async fn list_calls_returns_the_requested_page() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let (status, body) = send(
            app(Some(state)),
            "GET",
            "/calls?page=1&page_size=2",
            Some(&token),
            Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["page"], 1);
        assert_eq!(body["page_size"], 2);
        assert!(body["calls"].as_array().unwrap().len() <= 2);
    }

    async fn stream_has_audit(state: &AppState, audit_id: &str) -> usize {
        let mut conn = state
            .redis
            .get_multiplexed_async_connection()
            .await
            .expect("redis");
        let reply: redis::streams::StreamRangeReply = redis::cmd("XRANGE")
            .arg(shared::AUDIT_JOBS_STREAM)
            .arg("-")
            .arg("+")
            .query_async(&mut conn)
            .await
            .expect("read stream");
        reply
            .ids
            .iter()
            .filter(|entry| entry.get::<String>("audit_id").as_deref() == Some(audit_id))
            .count()
    }

    #[tokio::test]
    async fn new_call_publishes_one_job() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let call_id = format!("T-{}", uuid::Uuid::new_v4());
        let body = sample(&call_id, "A-01");
        let (status, first) = send(
            app(Some(state.clone())),
            "POST",
            "/calls",
            Some(&token),
            Body::from(body.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        let audit_id = first["audit_id"].as_str().unwrap().to_string();
        assert_eq!(stream_has_audit(&state, &audit_id).await, 1);

        let (status, _) = send(
            app(Some(state.clone())),
            "POST",
            "/calls",
            Some(&token),
            Body::from(body),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(stream_has_audit(&state, &audit_id).await, 1);
    }

    #[tokio::test]
    async fn sweeper_finds_a_queued_audit_after_five_minutes() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let call_id = format!("T-{}", uuid::Uuid::new_v4());
        let (status, body) = send(
            app(Some(state.clone())),
            "POST",
            "/calls",
            Some(&token),
            Body::from(sample(&call_id, "A-01")),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        let audit_id = body["audit_id"].as_str().unwrap().to_string();
        let audit_uuid = uuid::Uuid::parse_str(&audit_id).unwrap();

        let fresh = repo::stale_queued_audits(&state.pool).await.unwrap();
        assert!(!fresh.contains(&audit_uuid));

        sqlx::query(
            "UPDATE audits SET status = 'queued', created_at = now() - interval '6 minutes' WHERE id = $1",
        )
            .bind(audit_uuid)
            .execute(&state.pool)
            .await
            .unwrap();

        let stale = repo::stale_queued_audits(&state.pool).await.unwrap();
        assert!(stale.contains(&audit_uuid));
        queue::publish_job(&state.redis, audit_uuid).await.unwrap();
        assert!(stream_has_audit(&state, &audit_id).await >= 2);
    }

    #[cfg(feature = "integration")]
    #[tokio::test]
    async fn integration_database_has_call_tables() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let row: (i64,) = sqlx::query_as("SELECT count(*) FROM calls")
            .fetch_one(&state.pool)
            .await
            .unwrap();
        assert!(row.0 >= 0);
        let held: (i64,) = sqlx::query_as("SELECT count(*) FROM held_calls")
            .fetch_one(&state.pool)
            .await
            .unwrap();
        assert!(held.0 >= 0);
    }

    #[tokio::test]
    async fn docs_page_loads_the_spec() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let response = app(Some(state))
            .oneshot(Request::builder().uri("/docs").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(body.contains("/openapi.json"));
    }

    #[tokio::test]
    async fn metrics_returns_counts() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let token = session(&state, false).await;
        let (status, body) = send(
            app(Some(state)),
            "GET",
            "/metrics",
            Some(&token),
            Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body["done"].as_i64().unwrap_or(-1) >= 0);
        assert!(body.get("avg_latency_ms").is_some());
        assert!(body.get("avg_cost_usd").is_some());
    }

    #[tokio::test]
    async fn agent_cannot_read_other_agent_call() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let supervisor = session(&state, false).await;
        let agent = session(&state, true).await;
        let call_id = format!("T-{}", uuid::Uuid::new_v4());
        let _ = send(
            app(Some(state.clone())),
            "POST",
            "/calls",
            Some(&supervisor),
            Body::from(sample(&call_id, "A-99")),
        )
        .await;
        let (status, _) = send(
            app(Some(state)),
            "GET",
            &format!("/calls/{call_id}"),
            Some(&agent),
            Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn agent_cannot_upload_another_agent_call() {
        let Some(state) = state().await else {
            eprintln!("skip: database or redis not set");
            return;
        };
        let agent = session(&state, true).await;
        let call_id = format!("T-{}", uuid::Uuid::new_v4());
        let (status, body) = send(
            app(Some(state.clone())),
            "POST",
            "/calls",
            Some(&agent),
            Body::from(sample(&call_id, "A-99")),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["status"], "forbidden");
        let stored = repo::find_call_by_call_id(&state.pool, &call_id)
            .await
            .unwrap();
        assert!(stored.is_none());
    }
}
