use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, thiserror::Error)]
pub enum SpritesError {
    #[error("Sprites API token not configured")]
    NotConfigured,
    #[error("Sprites API HTTP {status}: {detail}")]
    Api { status: u16, detail: String },
    #[error("Sprites transport error: {0}")]
    Transport(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecResult {
    pub exit_status: i32,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Clone)]
pub struct SpritesClient {
    http: Client,
    api_base: String,
    api_version: String,
    token: Option<String>,
}

impl SpritesClient {
    pub fn new(api_base: String, api_version: String, token: Option<String>) -> Self {
        Self {
            http: Client::new(),
            api_base: api_base.trim_end_matches('/').to_string(),
            api_version,
            token,
        }
    }

    pub fn is_configured(&self) -> bool {
        self.token
            .as_deref()
            .map(|t| !t.trim().is_empty())
            .unwrap_or(false)
    }

    fn bearer(&self) -> Result<&str, SpritesError> {
        self.token
            .as_deref()
            .filter(|t| !t.trim().is_empty())
            .ok_or(SpritesError::NotConfigured)
    }

    /// Parses Sprites 2 `application/x-ndjson` response returned by `/exec` even when `stream: false`.
    pub fn parse_exec_ndjson(raw: &str) -> Result<ExecResult, SpritesError> {
        if let Ok(val) = serde_json::from_str::<Value>(raw) {
            if val.get("type").and_then(|v| v.as_str()) == Some("exec")
                || val.get("stdout").is_some()
            {
                return Ok(ExecResult {
                    exit_status: val.get("exit_status").and_then(|v| v.as_i64()).unwrap_or(0)
                        as i32,
                    stdout: val
                        .get("stdout")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string(),
                    stderr: val
                        .get("stderr")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string(),
                });
            }
        }

        let mut last_exec: Option<Value> = None;
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(ev) = serde_json::from_str::<Value>(trimmed) {
                match ev.get("type").and_then(|v| v.as_str()) {
                    Some("exec") => last_exec = Some(ev),
                    Some("error") => {
                        return Err(SpritesError::Api {
                            status: 500,
                            detail: ev.to_string(),
                        });
                    }
                    _ => {}
                }
            }
        }

        let ev = last_exec.ok_or_else(|| {
            SpritesError::Transport("Missing final exec event in NDJSON stream".to_string())
        })?;
        Ok(ExecResult {
            exit_status: ev.get("exit_status").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
            stdout: ev
                .get("stdout")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string(),
            stderr: ev
                .get("stderr")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string(),
        })
    }

    pub async fn get_sprite(&self, name: &str) -> Result<Value, SpritesError> {
        let token = self.bearer()?;
        let resp = self
            .http
            .get(format!("{}/v1/sprites/{name}", self.api_base))
            .bearer_auth(token)
            .header("Sprites-Api-Version", &self.api_version)
            .send()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        if !status.is_success() {
            return Err(SpritesError::Api {
                status: status.as_u16(),
                detail: body.chars().take(240).collect(),
            });
        }
        serde_json::from_str(&body).map_err(|e| SpritesError::Transport(e.to_string()))
    }

    pub async fn write_file(
        &self,
        name: &str,
        remote_path: &str,
        bytes: &[u8],
    ) -> Result<(), SpritesError> {
        let token = self.bearer()?;
        let resp = self
            .http
            .put(format!("{}/v1/sprites/{name}/fs/write", self.api_base))
            .query(&[("path", remote_path), ("mkdirParents", "true")])
            .bearer_auth(token)
            .header("Sprites-Api-Version", &self.api_version)
            .header("Content-Type", "application/octet-stream")
            .body(bytes.to_vec())
            .send()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        let status = resp.status();
        if !status.is_success() {
            let detail = resp.text().await.unwrap_or_default();
            return Err(SpritesError::Api {
                status: status.as_u16(),
                detail: detail.chars().take(240).collect(),
            });
        }
        Ok(())
    }

    pub async fn exec_command(
        &self,
        name: &str,
        argv: &[String],
        timeout_ms: u64,
    ) -> Result<ExecResult, SpritesError> {
        let token = self.bearer()?;
        let resp = self
            .http
            .post(format!("{}/v1/sprites/{name}/exec", self.api_base))
            .bearer_auth(token)
            .header("Sprites-Api-Version", &self.api_version)
            .json(&json!({
                "argv": argv,
                "stream": false,
                "timeout_ms": timeout_ms
            }))
            .send()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        if !status.is_success() {
            return Err(SpritesError::Api {
                status: status.as_u16(),
                detail: body.chars().take(240).collect(),
            });
        }
        Self::parse_exec_ndjson(&body)
    }

    pub async fn stop_sprite(&self, name: &str, cold: bool) -> Result<(), SpritesError> {
        let token = self.bearer()?;
        let payload = if cold {
            json!({ "cold": true })
        } else {
            json!({})
        };
        let resp = self
            .http
            .post(format!("{}/v1/sprites/{name}/stop", self.api_base))
            .bearer_auth(token)
            .header("Sprites-Api-Version", &self.api_version)
            .json(&payload)
            .send()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        let status = resp.status();
        if !status.is_success() {
            let detail = resp.text().await.unwrap_or_default();
            return Err(SpritesError::Api {
                status: status.as_u16(),
                detail: detail.chars().take(240).collect(),
            });
        }
        Ok(())
    }

    fn parse_json_or_ndjson(body: &str) -> Result<Value, SpritesError> {
        if let Ok(val) = serde_json::from_str::<Value>(body) {
            return Ok(val);
        }
        body.lines()
            .rev()
            .find_map(|ln| {
                let t = ln.trim();
                if t.is_empty() {
                    None
                } else {
                    serde_json::from_str::<Value>(t).ok()
                }
            })
            .ok_or_else(|| SpritesError::Transport("Invalid JSON/NDJSON response".to_string()))
    }

    pub async fn create_checkpoint(
        &self,
        name: &str,
        id: Option<&str>,
        comment: &str,
    ) -> Result<Value, SpritesError> {
        let token = self.bearer()?;
        let mut payload = json!({ "comment": comment });
        if let Some(cp_id) = id {
            payload["id"] = json!(cp_id);
        }
        let resp = self
            .http
            .post(format!("{}/v1/sprites/{name}/checkpoint", self.api_base))
            .bearer_auth(token)
            .header("Sprites-Api-Version", &self.api_version)
            .json(&payload)
            .send()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        if !status.is_success() {
            return Err(SpritesError::Api {
                status: status.as_u16(),
                detail: body.chars().take(240).collect(),
            });
        }
        Self::parse_json_or_ndjson(&body)
    }

    pub async fn list_checkpoints(&self, name: &str) -> Result<Value, SpritesError> {
        let token = self.bearer()?;
        let resp = self
            .http
            .get(format!("{}/v1/sprites/{name}/checkpoints", self.api_base))
            .bearer_auth(token)
            .header("Sprites-Api-Version", &self.api_version)
            .send()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        if !status.is_success() {
            return Err(SpritesError::Api {
                status: status.as_u16(),
                detail: body.chars().take(240).collect(),
            });
        }
        serde_json::from_str(&body).map_err(|e| SpritesError::Transport(e.to_string()))
    }

    pub async fn restore_checkpoint(
        &self,
        name: &str,
        checkpoint_id: &str,
    ) -> Result<Value, SpritesError> {
        let token = self.bearer()?;
        let resp = self
            .http
            .post(format!("{}/v1/sprites/{name}/restore", self.api_base))
            .bearer_auth(token)
            .header("Sprites-Api-Version", &self.api_version)
            .json(&json!({ "id": checkpoint_id }))
            .send()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        if !status.is_success() {
            return Err(SpritesError::Api {
                status: status.as_u16(),
                detail: body.chars().take(240).collect(),
            });
        }
        Self::parse_json_or_ndjson(&body)
    }

    pub async fn get_network_policy(&self, name: &str) -> Result<Value, SpritesError> {
        let token = self.bearer()?;
        let resp = self
            .http
            .get(format!(
                "{}/v1/sprites/{name}/policy/network",
                self.api_base
            ))
            .bearer_auth(token)
            .header("Sprites-Api-Version", &self.api_version)
            .send()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| SpritesError::Transport(e.to_string()))?;
        if !status.is_success() {
            return Err(SpritesError::Api {
                status: status.as_u16(),
                detail: body.chars().take(240).collect(),
            });
        }
        serde_json::from_str(&body).map_err(|e| SpritesError::Transport(e.to_string()))
    }
}
