use async_trait::async_trait;
use axum::http::HeaderMap;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use bytes::Bytes;
use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use reqwest::{multipart, Client};
use serde::Deserialize;
use sha2::Sha256;
use subtle::ConstantTimeEq;

use super::{AuthError, RemoteFile, StorageConnector, StorageError};
use crate::config::AppConfig;

type HmacSha256 = Hmac<Sha256>;

pub const MAX_WEBHOOK_SKEW_SECS: i64 = 600;

#[derive(Clone)]
pub struct BoxConnector {
    client: Client,
    primary_key: Option<String>,
    secondary_key: Option<String>,
    sprites_api_base: String,
    sprites_api_token: Option<String>,
    sprites_api_version: String,
    box_connector_id: Option<String>,
    gateway_sprite_name: String,
}

impl BoxConnector {
    pub fn from_config(config: &AppConfig) -> Self {
        Self {
            client: Client::new(),
            primary_key: config.box_webhook_primary_key.clone(),
            secondary_key: config.box_webhook_secondary_key.clone(),
            sprites_api_base: config.sprites_api_base.clone(),
            sprites_api_token: config.sprites_api_token.clone(),
            sprites_api_version: config.sprites_api_version.clone(),
            box_connector_id: config.box_connector_id.clone(),
            gateway_sprite_name: std::env::var("BOX_GATEWAY_SPRITE_NAME")
                .unwrap_or_else(|_| "dropsprite-box-dev".to_string()),
        }
    }

    pub fn compute_signature_b64(key: &str, raw_body: &[u8], delivery_timestamp: &str) -> String {
        let mut mac =
            HmacSha256::new_from_slice(key.as_bytes()).expect("HMAC accepts any key length");
        mac.update(raw_body);
        mac.update(delivery_timestamp.as_bytes());
        BASE64.encode(mac.finalize().into_bytes())
    }

    fn verify_with_now(
        &self,
        headers: &HeaderMap,
        body: &[u8],
        now: DateTime<Utc>,
    ) -> Result<(), AuthError> {
        let primary_key = self
            .primary_key
            .as_deref()
            .filter(|k| !k.is_empty())
            .ok_or(AuthError::KeyNotConfigured)?;

        let timestamp = headers
            .get("box-delivery-timestamp")
            .and_then(|v| v.to_str().ok())
            .ok_or(AuthError::MissingHeaders)?;

        let parsed = DateTime::parse_from_rfc3339(timestamp)
            .map_err(|_| AuthError::InvalidTimestamp)?
            .with_timezone(&Utc);
        let skew = (now - parsed).num_seconds().abs();
        if skew > MAX_WEBHOOK_SKEW_SECS {
            return Err(AuthError::ReplayExpired);
        }

        let sig_primary = headers
            .get("box-signature-primary")
            .and_then(|v| v.to_str().ok());
        let sig_secondary = headers
            .get("box-signature-secondary")
            .and_then(|v| v.to_str().ok());

        if sig_primary.is_none() && sig_secondary.is_none() {
            return Err(AuthError::MissingHeaders);
        }

        if let Some(sig) = sig_primary {
            let expected = Self::compute_signature_b64(primary_key, body, timestamp);
            if expected.as_bytes().ct_eq(sig.as_bytes()).into() {
                return Ok(());
            }
        }

        if let (Some(sec_key), Some(sig)) = (self.secondary_key.as_deref(), sig_secondary) {
            if !sec_key.is_empty() {
                let expected = Self::compute_signature_b64(sec_key, body, timestamp);
                if expected.as_bytes().ct_eq(sig.as_bytes()).into() {
                    return Ok(());
                }
            }
        }

        Err(AuthError::SignatureMismatch)
    }

    /// Sprites 2 `/exec` returns `application/x-ndjson` even when `stream: false`.
    /// This helper extracts stdout from the final `{"type":"exec", ...}` event.
    pub fn parse_ndjson_exec_stdout(raw: &str) -> Result<String, StorageError> {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) {
            if let Some(stdout) = val.get("stdout").and_then(|v| v.as_str()) {
                return Ok(stdout.to_string());
            }
        }
        let mut last_exec: Option<serde_json::Value> = None;
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(ev) = serde_json::from_str::<serde_json::Value>(trimmed) {
                if ev.get("type").and_then(|v| v.as_str()) == Some("exec") {
                    last_exec = Some(ev);
                }
            }
        }
        if let Some(ev) = last_exec {
            Ok(ev
                .get("stdout")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string())
        } else {
            Err(StorageError::Transport(
                "Missing exec result event in Sprites 2 NDJSON response".to_string(),
            ))
        }
    }

    fn gateway_base(&self) -> Result<String, StorageError> {
        let conn_id = self
            .box_connector_id
            .as_deref()
            .ok_or_else(|| StorageError::NotConfigured("BOX_CONNECTOR_ID".to_string()))?;
        // Sprites 2 mandatory internal gateway URL (api.sprites.dev returns 404 inside Sprites 2).
        Ok(format!("http://sprite.internal/v1/gateway/box/{conn_id}"))
    }

    async fn exec_in_box_sprite(&self, py_code: &str) -> Result<String, StorageError> {
        let token = self
            .sprites_api_token
            .as_deref()
            .ok_or_else(|| StorageError::NotConfigured("SPRITES_API_TOKEN".to_string()))?;
        let url = format!(
            "{}/v1/sprites/{}/exec",
            self.sprites_api_base.trim_end_matches('/'),
            self.gateway_sprite_name
        );
        let resp = self
            .client
            .post(&url)
            .bearer_auth(token)
            .header("Sprites-Api-Version", &self.sprites_api_version)
            .json(&serde_json::json!({
                "argv": ["python3", "-c", py_code],
                "stream": false,
                "timeout_ms": 30000
            }))
            .send()
            .await
            .map_err(|e| StorageError::Transport(e.to_string()))?;

        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| StorageError::Transport(e.to_string()))?;
        if !status.is_success() {
            return Err(StorageError::Gateway {
                status: status.as_u16(),
                detail: body.chars().take(240).collect(),
            });
        }
        Self::parse_ndjson_exec_stdout(&body)
    }

    /// Direct upload helper for callers using an already-scoped Box HTTP gateway URL.
    /// Places `attributes` multipart field strictly before `file` (required by Box Upload API).
    pub async fn build_multipart_upload(
        folder_id: &str,
        filename: &str,
        data: Vec<u8>,
    ) -> Result<multipart::Form, StorageError> {
        let attrs = serde_json::json!({
            "name": filename,
            "parent": { "id": folder_id }
        })
        .to_string();
        let file_part = multipart::Part::bytes(data).file_name(filename.to_string());
        Ok(multipart::Form::new()
            .text("attributes", attrs)
            .part("file", file_part))
    }
}

#[derive(Deserialize)]
struct BoxListResp {
    entries: Vec<BoxEntry>,
}

#[derive(Deserialize)]
struct BoxEntry {
    id: String,
    name: String,
    #[serde(rename = "type")]
    item_type: String,
    size: Option<u64>,
    sha1: Option<String>,
    modified_at: Option<String>,
}

#[async_trait]
impl StorageConnector for BoxConnector {
    fn provider(&self) -> &'static str {
        "box"
    }

    fn verify_webhook(&self, headers: &HeaderMap, body: &[u8]) -> Result<(), AuthError> {
        self.verify_with_now(headers, body, Utc::now())
    }

    async fn list_folder(&self, folder_id: &str) -> Result<Vec<RemoteFile>, StorageError> {
        let gw = self.gateway_base()?;
        if !folder_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(StorageError::Transport(
                "Invalid folder_id characters".to_string(),
            ));
        }
        let py = format!(
            "import json, urllib.request; \
             r=urllib.request.urlopen({url}, timeout=15); \
             print(r.read().decode('utf-8'))",
            url = serde_json::to_string(&format!(
                "{gw}/2.0/folders/{folder_id}/items?limit=100&fields=id,name,type,size,sha1,modified_at"
            ))
            .map_err(|e| StorageError::Transport(e.to_string()))?
        );
        let stdout = self.exec_in_box_sprite(&py).await?;
        let parsed: BoxListResp = serde_json::from_str(stdout.trim())
            .map_err(|e| StorageError::Transport(e.to_string()))?;
        Ok(parsed
            .entries
            .into_iter()
            .filter(|e| e.item_type == "file")
            .map(|e| RemoteFile {
                id: e.id,
                name: e.name,
                size: e.size,
                sha1: e.sha1,
                modified_at: e.modified_at,
            })
            .collect())
    }

    async fn download_file(&self, file_id: &str) -> Result<Bytes, StorageError> {
        let gw = self.gateway_base()?;
        if !file_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(StorageError::Transport(
                "Invalid file_id characters".to_string(),
            ));
        }
        let py = format!(
            "import base64, urllib.request; \
             data=urllib.request.urlopen({url}, timeout=20).read(); \
             print(base64.b64encode(data).decode('ascii'))",
            url = serde_json::to_string(&format!("{gw}/2.0/files/{file_id}/content"))
                .map_err(|e| StorageError::Transport(e.to_string()))?
        );
        let stdout = self.exec_in_box_sprite(&py).await?;
        let raw = BASE64
            .decode(stdout.trim())
            .map_err(|e| StorageError::Transport(e.to_string()))?;
        Ok(Bytes::from(raw))
    }

    async fn upload_artifact(
        &self,
        folder_id: &str,
        name: &str,
        data: &[u8],
    ) -> Result<RemoteFile, StorageError> {
        let gw = self.gateway_base()?;
        if !folder_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(StorageError::Transport(
                "Invalid folder_id characters".to_string(),
            ));
        }
        let safe_name = crate::scanner::sanitize_filename(name).0;
        let payload_b64 = BASE64.encode(data);
        let attrs_json = serde_json::json!({
            "name": safe_name,
            "parent": { "id": folder_id }
        })
        .to_string();
        let attrs_lit = serde_json::to_string(&attrs_json)
            .map_err(|e| StorageError::Transport(e.to_string()))?;
        let name_lit = serde_json::to_string(&safe_name)
            .map_err(|e| StorageError::Transport(e.to_string()))?;
        let url_lit = serde_json::to_string(&format!("{gw}/upload/files/content"))
            .map_err(|e| StorageError::Transport(e.to_string()))?;
        // Box Sprites 2 gateway upload path is /upload/files/content with attributes BEFORE file.
        let py = format!(
            "import base64, urllib.request, uuid; \
             b='----DS'+uuid.uuid4().hex; \
             attrs={attrs_lit}; \
             fn={name_lit}; \
             body=(f'--{{b}}\\r\\nContent-Disposition: form-data; name=\"attributes\"\\r\\n\\r\\n{{attrs}}\\r\\n' \
                   f'--{{b}}\\r\\nContent-Disposition: form-data; name=\"file\"; filename=\"{{fn}}\"\\r\\n\\r\\n').encode() \
                  + base64.b64decode('{payload_b64}') + f'\\r\\n--{{b}}--\\r\\n'.encode(); \
             req=urllib.request.Request({url_lit}, data=body, method='POST', headers={{'Content-Type': f'multipart/form-data; boundary={{b}}'}}); \
             print(urllib.request.urlopen(req, timeout=20).read().decode('utf-8'))"
        );
        let stdout = self.exec_in_box_sprite(&py).await?;
        let parsed: BoxListResp = serde_json::from_str(stdout.trim())
            .map_err(|e| StorageError::Transport(e.to_string()))?;
        let entry =
            parsed.entries.into_iter().next().ok_or_else(|| {
                StorageError::Transport("Box upload returned empty entries".into())
            })?;
        Ok(RemoteFile {
            id: entry.id,
            name: entry.name,
            size: entry.size,
            sha1: entry.sha1,
            modified_at: entry.modified_at,
        })
    }
}
