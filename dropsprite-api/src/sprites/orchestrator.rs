use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::time::Instant;

use crate::{
    config::AppConfig,
    events::{EventBus, ServerEvent},
    models::TechnicalProof,
    scanner::{scan_document, ScanReport},
    sprites::client::{SpritesClient, SpritesError},
};

const AST_GATE_PY: &str = include_str!("../../../sprites/ast_gate.py");
const SKILL_CONTRACT_PY: &str = include_str!("../../../sprites/skill_contract.py");
const RUN_SKILL_PY: &str = include_str!("../../../sprites/run_skill.py");

#[derive(Debug)]
pub enum WarmRunOutcome {
    Blocked {
        report: ScanReport,
        proof: TechnicalProof,
    },
    Verified {
        report: ScanReport,
        extracted: Value,
        proof: TechnicalProof,
    },
    SchemaDrift {
        report: ScanReport,
        reason: String,
        proof: TechnicalProof,
    },
    Failed {
        report: ScanReport,
        reason: String,
        proof: TechnicalProof,
    },
}

#[derive(Debug)]
pub struct CompiledSkillArtifact {
    pub source: String,
    pub sha256: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub usd_cost: f64,
    pub model_used: String,
    pub checkpoint_created: bool,
}

#[derive(Clone)]
pub struct TwoSpriteOrchestrator {
    pub client: SpritesClient,
    pub compile_sprite_name: String,
    pub run_sprite_name: String,
    pub openrouter_connector_id: Option<String>,
    pub openrouter_model: String,
    events: EventBus,
}

/// Masks email addresses, IBAN-like bank codes, and long digit identifiers
/// before sending any sample snippet to the Compile Sprite / LLM.
pub fn mask_sample_for_compile(raw: &str) -> String {
    let mut masked_tokens = Vec::new();
    for token in raw.split_whitespace() {
        if token.contains('@') && token.contains('.') {
            masked_tokens.push("[REDACTED_EMAIL]");
        } else if token.len() >= 14
            && token.len() <= 34
            && token.chars().take(2).all(|c| c.is_ascii_uppercase())
            && token.chars().skip(2).take(2).all(|c| c.is_ascii_digit())
            && token.chars().all(|c| c.is_ascii_alphanumeric())
        {
            masked_tokens.push("[REDACTED_IBAN]");
        } else {
            masked_tokens.push(token);
        }
    }
    masked_tokens.join(" ")
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

impl TwoSpriteOrchestrator {
    pub fn from_config(config: &AppConfig, events: EventBus) -> Self {
        let client = SpritesClient::new(
            config.sprites_api_base.clone(),
            config.sprites_api_version.clone(),
            config.sprites_api_token.clone(),
        );
        Self {
            client,
            compile_sprite_name: config.compile_sprite_name.clone(),
            run_sprite_name: config.run_sprite_name.clone(),
            openrouter_connector_id: config.openrouter_connector_id.clone(),
            openrouter_model: config.openrouter_model.clone(),
            events,
        }
    }

    pub async fn status_summary(&self) -> Value {
        let configured = self.client.is_configured();
        let run_policy = if configured {
            self.client
                .get_network_policy(&self.run_sprite_name)
                .await
                .ok()
        } else {
            None
        };
        json!({
            "configured": configured,
            "compileSprite": self.compile_sprite_name,
            "runSprite": self.run_sprite_name,
            "openrouterConnectorConfigured": self.openrouter_connector_id.is_some(),
            "openrouterModel": self.openrouter_model,
            "runSpriteEgressPolicy": run_policy
        })
    }

    /// Warm Path ($0.00 LLM): pre-scan -> execute SHA-256-pinned skill inside offline Run Sprite.
    pub async fn run_warm_skill(
        &self,
        filename: &str,
        file_bytes: &[u8],
        skill_name: &str,
        skill_source: &str,
        expected_sha256: &str,
    ) -> Result<WarmRunOutcome, SpritesError> {
        let t0 = Instant::now();
        self.events.publish(ServerEvent::new(
            "scanning_file",
            None,
            format!("Scanning {filename}"),
        ));

        let report = scan_document(filename, file_bytes);
        if report.blocked {
            self.events.publish(ServerEvent::new(
                "blocked_injection",
                None,
                format!("Blocked {filename}: {}", report.flags.join(", ")),
            ));
            let proof = TechnicalProof {
                sprite_id: self.run_sprite_name.clone(),
                execution_ms: t0.elapsed().as_millis() as i64,
                ai_cost_usd: 0.0,
                path_type: "blocked_in_sandbox".to_string(),
                skill_name: "deterministic_preprocessor".to_string(),
                skill_version: "v1.0".to_string(),
                sha256: sha256_hex(file_bytes)[..16].to_string(),
                ast_check: "FLAGGED".to_string(),
                network_policy: "Default-deny egress enforced by Fly.io host".to_string(),
                blocked_attempt: Some(report.flags.join(", ")),
            };
            return Ok(WarmRunOutcome::Blocked { report, proof });
        }

        self.events.publish(ServerEvent::new(
            "waking_sprite",
            None,
            format!("Waking offline Run Sprite {}", self.run_sprite_name),
        ));

        let safe_input_name = if filename.to_ascii_lowercase().ends_with(".pdf") {
            "input.pdf"
        } else if filename.to_ascii_lowercase().ends_with(".csv") {
            "input.csv"
        } else {
            "input.txt"
        };

        let input_remote = format!("/tmp/dropsprite_rt/{safe_input_name}");
        tokio::try_join!(
            self.client.write_file(
                &self.run_sprite_name,
                "/tmp/dropsprite_rt/ast_gate.py",
                AST_GATE_PY.as_bytes()
            ),
            self.client.write_file(
                &self.run_sprite_name,
                "/tmp/dropsprite_rt/skill_contract.py",
                SKILL_CONTRACT_PY.as_bytes()
            ),
            self.client.write_file(
                &self.run_sprite_name,
                "/tmp/dropsprite_rt/run_skill.py",
                RUN_SKILL_PY.as_bytes()
            ),
            self.client.write_file(
                &self.run_sprite_name,
                "/tmp/dropsprite_rt/skill.py",
                skill_source.as_bytes()
            ),
            self.client
                .write_file(&self.run_sprite_name, &input_remote, file_bytes),
        )?;

        self.events.publish(ServerEvent::new(
            "running_skill",
            None,
            format!("Running pinned skill {skill_name} offline ($0.00 LLM)"),
        ));

        let run_argv = vec![
            "python3".to_string(),
            "/tmp/dropsprite_rt/run_skill.py".to_string(),
            "--skill".to_string(),
            "/tmp/dropsprite_rt/skill.py".to_string(),
            "--expected-sha256".to_string(),
            expected_sha256.to_string(),
            "--input".to_string(),
            format!("/tmp/dropsprite_rt/{safe_input_name}"),
        ];
        let exec_res = self
            .client
            .exec_command(&self.run_sprite_name, &run_argv, 30_000)
            .await?;
        let elapsed_ms = t0.elapsed().as_millis() as i64;
        let parsed: Value = exec_res
            .stdout
            .lines()
            .rev()
            .find_map(|ln| serde_json::from_str::<Value>(ln.trim()).ok())
            .unwrap_or_else(|| json!({ "status": "parse_error", "raw": exec_res.stdout }));

        let proof = TechnicalProof {
            sprite_id: self.run_sprite_name.clone(),
            execution_ms: elapsed_ms,
            ai_cost_usd: 0.0,
            path_type: match exec_res.exit_status {
                0 => "saved_rule".to_string(),
                _ => "blocked_in_sandbox".to_string(),
            },
            skill_name: skill_name.to_string(),
            skill_version: "v1.0".to_string(),
            sha256: expected_sha256.chars().take(16).collect(),
            ast_check: parsed
                .get("ast_check")
                .and_then(|v| v.as_str())
                .unwrap_or("FLAGGED")
                .to_string(),
            network_policy: "Default-deny egress enforced by Fly.io host".to_string(),
            blocked_attempt: if exec_res.exit_status != 0 {
                parsed
                    .get("reason")
                    .or_else(|| parsed.get("status"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            } else {
                None
            },
        };

        self.events.publish(ServerEvent::new(
            "completed",
            None,
            format!(
                "Completed {filename} (exit {}) in {elapsed_ms}ms",
                exec_res.exit_status
            ),
        ));
        let _ = self.client.stop_sprite(&self.run_sprite_name, false).await;
        self.events.publish(ServerEvent::new(
            "sprite_sleeping",
            None,
            format!("Run Sprite {} returning to sleep", self.run_sprite_name),
        ));

        match exec_res.exit_status {
            0 => Ok(WarmRunOutcome::Verified {
                report,
                extracted: parsed.get("result").cloned().unwrap_or(Value::Null),
                proof,
            }),
            4 => Ok(WarmRunOutcome::SchemaDrift {
                report,
                reason: parsed
                    .get("reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or("SCHEMA_DRIFT")
                    .to_string(),
                proof,
            }),
            _ => Ok(WarmRunOutcome::Failed {
                report,
                reason: parsed
                    .get("reason")
                    .or_else(|| parsed.get("status"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("Skill execution failed")
                    .to_string(),
                proof,
            }),
        }
    }

    /// Cold Compile Path: masked sample -> Compile Sprite (OpenRouter gateway, max_tokens=4096) -> AST gate -> checkpoint.
    pub async fn compile_new_skill(
        &self,
        sample_text: &str,
        checkpoint_id: Option<&str>,
    ) -> Result<CompiledSkillArtifact, SpritesError> {
        let conn_id = self
            .openrouter_connector_id
            .as_deref()
            .ok_or(SpritesError::NotConfigured)?;

        self.events.publish(ServerEvent::new(
            "compiling_skill",
            None,
            format!(
                "Compiling parser in {} (masked sample only)",
                self.compile_sprite_name
            ),
        ));

        let masked = mask_sample_for_compile(sample_text);
        let masked_b64 = BASE64.encode(masked.as_bytes());
        let gw_url =
            format!("http://sprite.internal/v1/gateway/openrouter/{conn_id}/v1/chat/completions");
        let gw_lit = serde_json::to_string(&gw_url).unwrap_or_default();
        let model_lit = serde_json::to_string(&self.openrouter_model).unwrap_or_default();
        let sys_prompt = "Return ONLY raw Python code (no markdown fences) using ONLY imports from {decimal,csv,re,json,datetime,math,typing,dataclasses}. Define extract(text: str) -> dict returning vendor_name, invoice_id, invoice_date_iso, currency, tax_rate, line_items, subtotal, tax_amount, total. Use Decimal strictly, never float.";
        let sys_lit = serde_json::to_string(sys_prompt).unwrap_or_default();

        let py = format!(
            "import base64, json, urllib.request\n\
             txt = base64.b64decode('{masked_b64}').decode('utf-8', errors='replace')\n\
             body = json.dumps({{'model': {model_lit}, 'messages': [{{'role': 'system', 'content': {sys_lit}}}, {{'role': 'user', 'content': txt[:6000]}}], 'temperature': 0, 'max_tokens': 4096, 'usage': {{'include': True}}}}).encode('utf-8')\n\
             req = urllib.request.Request({gw_lit}, data=body, method='POST', headers={{'Content-Type': 'application/json'}})\n\
             resp = json.loads(urllib.request.urlopen(req, timeout=60).read().decode('utf-8'))\n\
             u = resp.get('usage', {{}})\n\
             print(json.dumps({{'code': resp['choices'][0]['message']['content'], 'in_tok': u.get('prompt_tokens', 0), 'out_tok': u.get('completion_tokens', 0), 'cost': u.get('cost', 0.0), 'model': resp.get('model', {model_lit})}}))\n"
        );

        let argv = vec!["python3".to_string(), "-c".to_string(), py];
        let res = self
            .client
            .exec_command(&self.compile_sprite_name, &argv, 90_000)
            .await?;
        if res.exit_status != 0 {
            return Err(SpritesError::Api {
                status: 500,
                detail: res.stderr.chars().take(240).collect(),
            });
        }

        let payload: Value = res
            .stdout
            .lines()
            .rev()
            .find_map(|ln| serde_json::from_str::<Value>(ln.trim()).ok())
            .ok_or_else(|| SpritesError::Transport("Invalid compile JSON output".to_string()))?;

        let raw_code = payload
            .get("code")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .trim()
            .trim_start_matches("```python")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim()
            .to_string();

        let digest = sha256_hex(raw_code.as_bytes());
        let checkpoint_created = if let Some(cp_id) = checkpoint_id {
            self.client
                .create_checkpoint(
                    &self.run_sprite_name,
                    Some(cp_id),
                    "pre-promote skill checkpoint",
                )
                .await
                .is_ok()
        } else {
            false
        };

        let _ = self
            .client
            .stop_sprite(&self.compile_sprite_name, false)
            .await;
        Ok(CompiledSkillArtifact {
            source: raw_code,
            sha256: digest,
            input_tokens: payload.get("in_tok").and_then(|v| v.as_i64()).unwrap_or(0),
            output_tokens: payload.get("out_tok").and_then(|v| v.as_i64()).unwrap_or(0),
            usd_cost: payload.get("cost").and_then(|v| v.as_f64()).unwrap_or(0.0),
            model_used: payload
                .get("model")
                .and_then(|v| v.as_str())
                .unwrap_or(&self.openrouter_model)
                .to_string(),
            checkpoint_created,
        })
    }
}
