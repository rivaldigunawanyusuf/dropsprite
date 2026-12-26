use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub bind_addr: String,
    pub database_url: String,
    pub allowed_origins: Vec<String>,
    pub sandbox_mode: bool,
    pub session_secret: String,
    pub static_dir: Option<String>,
    pub sprites_api_base: String,
    pub sprites_api_token: Option<String>,
    pub sprites_api_version: String,
    pub compile_sprite_name: String,
    pub run_sprite_name: String,
    pub box_connector_id: Option<String>,
    pub box_watch_folder_id: Option<String>,
    pub box_outbox_folder_id: Option<String>,
    pub box_quarantine_folder_id: Option<String>,
    pub box_webhook_primary_key: Option<String>,
    pub box_webhook_secondary_key: Option<String>,
    pub openrouter_connector_id: Option<String>,
    pub openrouter_model: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();
        let allowed_origins = env::var("ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:5173,http://127.0.0.1:5173".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let sandbox_mode = env::var("SANDBOX_MODE")
            .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(true);

        let session_secret = env::var("SESSION_SECRET")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "dropsprite-local-dev-ephemeral-session-key".to_string());

        Self {
            bind_addr: env::var("DROPSPRITE_BIND_ADDR")
                .unwrap_or_else(|_| "127.0.0.1:8080".to_string()),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite://./dropsprite.sqlite?mode=rwc".to_string()),
            allowed_origins,
            sandbox_mode,
            session_secret,
            static_dir: env::var("STATIC_DIR").ok().filter(|s| !s.trim().is_empty()),
            sprites_api_base: env::var("SPRITES_API_BASE")
                .unwrap_or_else(|_| "https://api.sprites.dev".to_string()),
            sprites_api_token: env::var("SPRITES_API_TOKEN")
                .or_else(|_| env::var("SPRITES_TOKEN"))
                .ok()
                .filter(|s| !s.trim().is_empty()),
            sprites_api_version: env::var("SPRITES_API_VERSION")
                .unwrap_or_else(|_| "2026-12-01".to_string()),
            compile_sprite_name: env::var("COMPILE_SPRITE_NAME")
                .unwrap_or_else(|_| "dropsprite-compile-dev".to_string()),
            run_sprite_name: env::var("RUN_SPRITE_NAME")
                .unwrap_or_else(|_| "dropsprite-run-dev".to_string()),
            box_connector_id: env::var("BOX_CONNECTOR_ID")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            box_watch_folder_id: env::var("BOX_WATCH_FOLDER_ID")
                .or_else(|_| env::var("BOX_TEST_FOLDER_ID"))
                .ok()
                .filter(|s| !s.trim().is_empty()),
            box_outbox_folder_id: env::var("BOX_OUTBOX_FOLDER_ID")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            box_quarantine_folder_id: env::var("BOX_QUARANTINE_FOLDER_ID")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            box_webhook_primary_key: env::var("BOX_WEBHOOK_PRIMARY_KEY")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            box_webhook_secondary_key: env::var("BOX_WEBHOOK_SECONDARY_KEY")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            openrouter_connector_id: env::var("OPENROUTER_CONNECTOR_ID")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            openrouter_model: env::var("OPENROUTER_MODEL")
                .unwrap_or_else(|_| "openai/gpt-4.1-mini".to_string()),
        }
    }

    pub fn for_test(database_url: String, sandbox_mode: bool) -> Self {
        Self {
            bind_addr: "127.0.0.1:0".to_string(),
            database_url,
            allowed_origins: vec!["http://localhost:5173".to_string()],
            sandbox_mode,
            session_secret: "test-session-secret-0123456789abcdef".to_string(),
            static_dir: None,
            sprites_api_base: "https://api.sprites.dev".to_string(),
            sprites_api_token: None,
            sprites_api_version: "2026-12-01".to_string(),
            compile_sprite_name: "dropsprite-compile-dev".to_string(),
            run_sprite_name: "dropsprite-run-dev".to_string(),
            box_connector_id: None,
            box_watch_folder_id: None,
            box_outbox_folder_id: None,
            box_quarantine_folder_id: None,
            box_webhook_primary_key: Some("test-box-primary-key".to_string()),
            box_webhook_secondary_key: Some("test-box-secondary-key".to_string()),
            openrouter_connector_id: None,
            openrouter_model: "openai/gpt-4.1-mini".to_string(),
        }
    }
}
