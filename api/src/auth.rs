use anyhow::{anyhow, Result};
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::Argon2;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Supervisor,
    Agent,
}

impl Role {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "supervisor" => Some(Self::Supervisor),
            "agent" => Some(Self::Agent),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Supervisor => "supervisor",
            Self::Agent => "agent",
        }
    }
}

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub username: String,
    pub role: Role,
    pub agent_id: Option<String>,
    pub permissions: Vec<String>,
    pub session_hash: String,
}

impl AuthUser {
    pub fn allows(&self, permission: &str) -> bool {
        self.permissions.iter().any(|item| item == permission)
    }

    pub fn can_read_calls(&self) -> bool {
        self.allows("calls.read_all") || self.allows("calls.read_own")
    }

    pub fn agent_filter(&self) -> Option<&str> {
        if self.allows("calls.read_all") {
            None
        } else {
            self.agent_id.as_deref().filter(|id| !id.is_empty())
        }
    }

    pub fn sees_no_calls(&self) -> bool {
        !self.allows("calls.read_all") && self.agent_filter().is_none()
    }

    pub fn can_upload_for(&self, agent_id: Option<&str>) -> bool {
        if self.allows("calls.read_all") {
            return true;
        }
        let Some(own) = self.agent_filter() else {
            return false;
        };
        match agent_id {
            Some(id) => id == own,
            None => false,
        }
    }

    pub fn can_see(&self, agent_id: &str) -> bool {
        if self.allows("calls.read_all") {
            true
        } else {
            self.allows("calls.read_own") && self.agent_id.as_deref() == Some(agent_id)
        }
    }
}

pub fn hash_password(password: &str) -> Result<String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|err| anyhow!("{err}"))
}

pub fn password_matches(password: &str, stored: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn token_hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub async fn ensure_users(pool: &PgPool) -> Result<()> {
    let supervisor =
        std::env::var("AUTH_SUPERVISOR_USERNAME").unwrap_or_else(|_| "supervisor".into());
    let agent = std::env::var("AUTH_AGENT_USERNAME").unwrap_or_else(|_| "agent".into());
    let agent_id = std::env::var("API_AGENT_ID").unwrap_or_else(|_| "A-01".into());
    seed_user(
        pool,
        &supervisor,
        &std::env::var("AUTH_SUPERVISOR_PASSWORD").unwrap_or_default(),
        "supervisor",
        None,
    )
    .await?;
    seed_user(
        pool,
        &agent,
        &std::env::var("AUTH_AGENT_PASSWORD").unwrap_or_default(),
        "agent",
        Some(agent_id.as_str()),
    )
    .await?;
    Ok(())
}

async fn seed_user(
    pool: &PgPool,
    username: &str,
    password: &str,
    role: &str,
    agent_id: Option<&str>,
) -> Result<()> {
    if username.is_empty() || password.is_empty() {
        return Ok(());
    }
    let password_hash = hash_password(password)?;
    let exists: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE username = $1")
        .bind(username)
        .fetch_optional(pool)
        .await?;
    if exists.is_some() {
        sqlx::query(
            "UPDATE users SET password_hash = $2, role = $3, agent_id = $4 WHERE username = $1",
        )
        .bind(username)
        .bind(password_hash)
        .bind(role)
        .bind(agent_id)
        .execute(pool)
        .await?;
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO users (username, password_hash, role, agent_id) VALUES ($1, $2, $3, $4)",
    )
    .bind(username)
    .bind(password_hash)
    .bind(role)
    .bind(agent_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn permissions_for(pool: &PgPool, role: &str) -> Result<Vec<String>> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT permission FROM role_permissions WHERE role = $1 ORDER BY permission",
    )
    .bind(role)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|row| row.0).collect())
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");
        let token = header.strip_prefix("Bearer ").unwrap_or("").trim();
        if token.is_empty() {
            return Err(unauthorized());
        }
        let session_hash = token_hash(token);
        let row: Option<(String, String, Option<String>)> = sqlx::query_as(
            r#"
            SELECT u.username, u.role, u.agent_id
            FROM sessions s
            JOIN users u ON u.id = s.user_id
            WHERE s.token_hash = $1 AND s.expires_at > now()
            "#,
        )
        .bind(&session_hash)
        .fetch_optional(&state.pool)
        .await
        .map_err(|_| unauthorized())?;
        let Some((username, role_name, agent_id)) = row else {
            return Err(unauthorized());
        };
        let Some(role) = Role::parse(&role_name) else {
            return Err(unauthorized());
        };
        let permissions = permissions_for(&state.pool, &role_name)
            .await
            .map_err(|_| unauthorized())?;
        Ok(Self {
            username,
            role,
            agent_id,
            permissions,
            session_hash,
        })
    }
}

pub fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({ "error": "unauthorized" })),
    )
        .into_response()
}

pub fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response()
}
