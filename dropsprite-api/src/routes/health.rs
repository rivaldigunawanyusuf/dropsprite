use axum::{extract::State, Json};
use serde_json::{json, Value};

use crate::AppState;

pub async fn healthz(State(state): State<AppState>) -> Json<Value> {
    let db_ok = sqlx::query_scalar::<_, i64>("SELECT 1")
        .fetch_one(&state.pool)
        .await
        .is_ok();

    Json(json!({
        "status": if db_ok { "ok" } else { "degraded" },
        "service": "dropsprite-api",
        "version": env!("CARGO_PKG_VERSION"),
        "database": if db_ok { "ok" } else { "error" },
        "sandboxMode": state.config.sandbox_mode,
        "spritesApiVersion": state.config.sprites_api_version,
        "boxConnectorConfigured": state.config.box_connector_id.is_some(),
        "openrouterConnectorConfigured": state.config.openrouter_connector_id.is_some()
    }))
}
