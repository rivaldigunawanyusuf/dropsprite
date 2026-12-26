use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue},
    response::IntoResponse,
    Json,
};
use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::{error::ApiError, AppState};

type HmacSha256 = Hmac<Sha256>;

pub const SESSION_COOKIE_NAME: &str = "dropsprite_session";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Owner,
    Approver,
    Auditor,
}

impl Role {
    pub fn parse(raw: &str) -> Result<Self, ApiError> {
        match raw.trim() {
            "Owner" => Ok(Role::Owner),
            "Approver" => Ok(Role::Approver),
            "Auditor (Read-Only)" | "Auditor" => Ok(Role::Auditor),
            _ => Err(ApiError::BadRequest(format!("Invalid role: {raw}"))),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Owner => "Owner",
            Role::Approver => "Approver",
            Role::Auditor => "Auditor (Read-Only)",
        }
    }

    pub fn can_review(&self) -> bool {
        matches!(self, Role::Owner | Role::Approver)
    }

    pub fn is_owner(&self) -> bool {
        matches!(self, Role::Owner)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthContext {
    pub persona_id: String,
    pub name: String,
    pub email: String,
    pub role: String,
    pub is_sandbox_default: bool,
}

impl AuthContext {
    pub fn parsed_role(&self) -> Role {
        Role::parse(&self.role).unwrap_or(Role::Auditor)
    }

    pub fn require_review(&self) -> Result<(), ApiError> {
        if !self.parsed_role().can_review() {
            return Err(ApiError::Forbidden(
                "Auditor (Read-Only) role cannot modify invoices, folders, or automations"
                    .to_string(),
            ));
        }
        Ok(())
    }

    pub fn require_owner(&self) -> Result<(), ApiError> {
        if !self.parsed_role().is_owner() {
            return Err(ApiError::Forbidden(
                "Owner role required for team and workspace administration".to_string(),
            ));
        }
        Ok(())
    }
}

fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

fn sign_token(secret: &str, token: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key size");
    mac.update(token.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

fn extract_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    let header_val = headers.get(header::COOKIE)?.to_str().ok()?;
    for pair in header_val.split(';') {
        let mut parts = pair.trim().splitn(2, '=');
        if parts.next()?.trim() == name {
            return parts.next().map(|v| v.trim().to_string());
        }
    }
    None
}

pub async fn resolve_auth(state: &AppState, headers: &HeaderMap) -> Result<AuthContext, ApiError> {
    if let Some(raw_cookie) = extract_cookie(headers, SESSION_COOKIE_NAME) {
        if let Some((token, sig)) = raw_cookie.split_once('.') {
            let expected = sign_token(&state.config.session_secret, token);
            if expected.as_bytes().ct_eq(sig.as_bytes()).into() {
                let token_hash = sha256_hex(token);
                let row: Option<(String, String, String, String, String)> = sqlx::query_as(
                    "SELECT persona_id, role, actor_name, email, expires_at FROM sessions WHERE token_hash = ?",
                )
                .bind(&token_hash)
                .fetch_optional(&state.pool)
                .await?;

                if let Some((persona_id, role, name, email, expires_at)) = row {
                    if let Ok(exp) = chrono::DateTime::parse_from_rfc3339(&expires_at) {
                        if exp.with_timezone(&Utc) > Utc::now() {
                            return Ok(AuthContext {
                                persona_id,
                                name,
                                email,
                                role,
                                is_sandbox_default: false,
                            });
                        }
                    }
                }
            }
        }
        return Err(ApiError::Unauthorized(
            "Session expired or invalid".to_string(),
        ));
    }

    if state.config.sandbox_mode {
        let role = if let Some(override_role) = headers
            .get("x-dropsprite-role")
            .and_then(|v| v.to_str().ok())
        {
            Role::parse(override_role)?.as_str().to_string()
        } else {
            "Owner".to_string()
        };
        return Ok(AuthContext {
            persona_id: "clara".to_string(),
            name: "Clara Lin".to_string(),
            email: "clara.lin@meridianfoods.example".to_string(),
            role,
            is_sandbox_default: true,
        });
    }

    Err(ApiError::Unauthorized(
        "Authentication required".to_string(),
    ))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    pub email: Option<String>,
    pub name: Option<String>,
    pub persona_id: Option<String>,
    pub role: Option<String>,
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let persona_id = req.persona_id.unwrap_or_else(|| "clara".to_string());
    let name = req.name.unwrap_or_else(|| {
        if persona_id == "budi" {
            "Budi Santoso".to_string()
        } else {
            "Clara Lin".to_string()
        }
    });
    let email = req.email.unwrap_or_else(|| {
        if persona_id == "budi" {
            "budi.santoso@nusantaralogistics.example".to_string()
        } else {
            "clara.lin@meridianfoods.example".to_string()
        }
    });
    let role = match req.role {
        Some(r) => Role::parse(&r)?.as_str().to_string(),
        None => "Owner".to_string(),
    };

    let token = Uuid::new_v4().to_string();
    let token_hash = sha256_hex(&token);
    let sig = sign_token(&state.config.session_secret, &token);
    let now = Utc::now();
    let expires = now + Duration::hours(24);

    sqlx::query(
        "INSERT INTO sessions (token_hash, persona_id, role, actor_name, email, created_at, expires_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&token_hash)
    .bind(&persona_id)
    .bind(&role)
    .bind(&name)
    .bind(&email)
    .bind(now.to_rfc3339())
    .bind(expires.to_rfc3339())
    .execute(&state.pool)
    .await?;

    let cookie_value = format!(
        "{SESSION_COOKIE_NAME}={token}.{sig}; Path=/; HttpOnly; SameSite=Lax; Max-Age=86400"
    );
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie_value)
            .map_err(|_| ApiError::Internal("cookie error".to_string()))?,
    );

    Ok((
        headers,
        Json(AuthContext {
            persona_id,
            name,
            email,
            role,
            is_sandbox_default: false,
        }),
    ))
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    if let Some(raw_cookie) = extract_cookie(&headers, SESSION_COOKIE_NAME) {
        if let Some((token, _)) = raw_cookie.split_once('.') {
            let token_hash = sha256_hex(token);
            let _ = sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
                .bind(token_hash)
                .execute(&state.pool)
                .await;
        }
    }
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_static("dropsprite_session=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0"),
    );
    Ok((resp_headers, Json(serde_json::json!({ "ok": true }))))
}

pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<AuthContext>, ApiError> {
    let ctx = resolve_auth(&state, &headers).await?;
    Ok(Json(ctx))
}
