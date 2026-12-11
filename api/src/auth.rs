use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use crate::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Supervisor,
    Agent,
}

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub role: Role,
    pub agent_id: Option<String>,
}

impl AuthUser {
    pub fn agent_filter(&self) -> Option<&str> {
        match self.role {
            Role::Supervisor => None,
            Role::Agent => self.agent_id.as_deref(),
        }
    }

    pub fn can_see(&self, agent_id: &str) -> bool {
        match self.role {
            Role::Supervisor => true,
            Role::Agent => self.agent_id.as_deref() == Some(agent_id),
        }
    }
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
        if token == state.supervisor_token {
            return Ok(Self {
                role: Role::Supervisor,
                agent_id: None,
            });
        }
        if token == state.agent_token {
            return Ok(Self {
                role: Role::Agent,
                agent_id: Some(state.agent_id.clone()),
            });
        }
        Err(unauthorized())
    }
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({ "error": "unauthorized" })),
    )
        .into_response()
}
