use axum::{extract::State, http::HeaderMap, Json};
use bytes::Bytes;
use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{db::append_activity_tx, error::ApiError, events::ServerEvent, AppState};

#[derive(Debug, Deserialize)]
struct BoxWebhookPayload {
    id: Option<String>,
    trigger: Option<String>,
    source: Option<BoxWebhookSource>,
}

#[derive(Debug, Deserialize)]
struct BoxWebhookSource {
    id: Option<String>,
    name: Option<String>,
}

pub async fn box_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    raw_body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let connector = state
        .connectors
        .get("box")
        .ok_or_else(|| ApiError::Internal("Box connector not registered".to_string()))?;

    connector
        .verify_webhook(&headers, &raw_body)
        .map_err(|err| ApiError::Unauthorized(err.to_string()))?;

    let payload: BoxWebhookPayload = serde_json::from_slice(&raw_body)
        .map_err(|_| ApiError::BadRequest("Invalid Box webhook JSON payload".to_string()))?;

    let delivery_id = headers
        .get("box-delivery-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .or(payload.id)
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    let trigger_type = payload.trigger.unwrap_or_else(|| "UNKNOWN".to_string());
    let source_file_id = payload.source.as_ref().and_then(|s| s.id.clone());
    let source_name = payload
        .source
        .as_ref()
        .and_then(|s| s.name.clone())
        .unwrap_or_else(|| "unknown".to_string());

    let mut tx = state.pool.begin().await?;
    let inserted = sqlx::query(
        "INSERT OR IGNORE INTO webhook_deliveries (delivery_id, provider, trigger_type, source_file_id, received_at) VALUES (?, 'box', ?, ?, ?)",
    )
    .bind(&delivery_id)
    .bind(&trigger_type)
    .bind(&source_file_id)
    .bind(Utc::now().to_rfc3339())
    .execute(&mut *tx)
    .await?;

    let deduplicated = inserted.rows_affected() == 0;
    if !deduplicated {
        append_activity_tx(
            &mut tx,
            "Box Webhook",
            &format!("Verified webhook {trigger_type} ({source_name})"),
            &format!("Delivery {delivery_id} passed HMAC-SHA256 verification."),
            "folder",
        )
        .await?;
    }
    tx.commit().await?;

    if !deduplicated {
        state.events.publish(ServerEvent::new(
            "webhook_received",
            source_file_id,
            format!("Box {trigger_type}: {source_name}"),
        ));
    }

    Ok(Json(json!({
        "ok": true,
        "deliveryId": delivery_id,
        "deduplicated": deduplicated
    })))
}
