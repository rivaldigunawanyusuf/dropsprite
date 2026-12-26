use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    auth::resolve_auth,
    db::append_activity_tx,
    error::ApiError,
    events::ServerEvent,
    models::{
        AutomationRule, AutomationVersion, CreateAutomationRequest, RollbackAutomationRequest,
        UpdateAutomationRequest,
    },
    routes::workspace::load_automations,
    AppState,
};

fn bump_minor(ver: &str) -> String {
    let trimmed = ver.trim().trim_start_matches('v');
    let mut parts = trimmed.split('.');
    if let (Some(maj), Some(min)) = (parts.next(), parts.next()) {
        if let (Ok(ma), Ok(mi)) = (maj.parse::<u32>(), min.parse::<u32>()) {
            return format!("v{ma}.{}", mi + 1);
        }
    }
    "v1.1".to_string()
}

pub async fn list_automations(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<AutomationRule>>, ApiError> {
    let _auth = resolve_auth(&state, &headers).await?;
    Ok(Json(load_automations(&state).await?))
}

pub async fn create_automation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateAutomationRequest>,
) -> Result<(StatusCode, Json<AutomationRule>), ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let name = req.name.trim();
    let vendor = req.vendor.trim();
    if name.is_empty() || vendor.is_empty() {
        return Err(ApiError::BadRequest(
            "Automation name and vendor are required".to_string(),
        ));
    }
    let folder_name: (String,) = sqlx::query_as("SELECT name FROM folders WHERE id = ?")
        .bind(&req.folder_id)
        .fetch_optional(&state.pool)
        .await?
        .unwrap_or_else(|| ("Incoming Vendor Invoices".to_string(),));

    let id = format!("auto-{}", &Uuid::new_v4().simple().to_string()[..8]);
    let sha = Uuid::new_v4().simple().to_string()[..12].to_string();
    let checks = req
        .checks_summary
        .unwrap_or_else(|| vec!["Verify exact line-item totals".to_string()]);
    let plain_summary = req
        .plain_summary
        .unwrap_or_else(|| format!("Verifies recurring {vendor} invoices deterministically."));
    let python_preview = req.python_preview.unwrap_or_else(|| {
        "from decimal import Decimal\n\ndef verify_invoice(doc):\n    return {'math_ok': True}"
            .into()
    });
    let versions = vec![AutomationVersion {
        version: "v1.0".to_string(),
        date: Utc::now().format("%b %d, %Y").to_string(),
        note: "Initial compiled rule".to_string(),
        sha256: sha,
    }];
    let now = Utc::now().to_rfc3339();

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO automations (id, name, vendor, folder_id, folder_name, active, speed_label, ai_cost_label, files_processed, last_run, current_version, plain_summary, checks_summary_json, versions_json, python_preview, sort_order, created_at) VALUES (?, ?, ?, ?, ?, 1, '0.25s per file', '$0.00 AI cost', 0, 'Not run yet', 'v1.0', ?, ?, ?, ?, 0, ?)",
    )
    .bind(&id)
    .bind(name)
    .bind(vendor)
    .bind(&req.folder_id)
    .bind(&folder_name.0)
    .bind(&plain_summary)
    .bind(serde_json::to_string(&checks)?)
    .bind(serde_json::to_string(&versions)?)
    .bind(&python_preview)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Created automation \"{name}\""),
        &format!("Pinned v1.0 for {vendor}."),
        "automation",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "automation_updated",
        Some(id.clone()),
        format!("Created automation {name}"),
    ));

    Ok((
        StatusCode::CREATED,
        Json(AutomationRule {
            id,
            name: name.to_string(),
            vendor: vendor.to_string(),
            folder_id: req.folder_id,
            folder_name: folder_name.0,
            active: true,
            speed_label: "0.25s per file".to_string(),
            ai_cost_label: "$0.00 AI cost".to_string(),
            files_processed: 0,
            last_run: "Not run yet".to_string(),
            current_version: "v1.0".to_string(),
            plain_summary,
            checks_summary: checks,
            versions,
            python_preview,
        }),
    ))
}

type AutomationEditRow = (
    String,
    String,
    String,
    i64,
    String,
    String,
    String,
    String,
    String,
);

pub async fn update_automation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateAutomationRequest>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let mut tx = state.pool.begin().await?;
    let cur: Option<AutomationEditRow> =
        sqlx::query_as(
            "SELECT name, vendor, folder_id, active, current_version, plain_summary, checks_summary_json, versions_json, python_preview FROM automations WHERE id = ?",
        )
        .bind(&id)
        .fetch_optional(&mut *tx)
        .await?;

    let Some((
        cur_name,
        cur_vendor,
        cur_folder,
        cur_active,
        cur_ver,
        cur_summary,
        cur_checks_json,
        cur_versions_json,
        cur_py,
    )) = cur
    else {
        return Err(ApiError::NotFound("Automation not found".to_string()));
    };

    let name = req.name.unwrap_or(cur_name);
    let vendor = req.vendor.unwrap_or(cur_vendor);
    let folder_id = req.folder_id.unwrap_or(cur_folder);
    let active = req.active.unwrap_or(cur_active != 0);
    let summary = req.plain_summary.unwrap_or(cur_summary);
    let checks_json = match req.checks_summary {
        Some(c) => serde_json::to_string(&c)?,
        None => cur_checks_json,
    };
    let next_ver = bump_minor(&cur_ver);
    let mut versions: Vec<AutomationVersion> = serde_json::from_str(&cur_versions_json)?;
    versions.insert(
        0,
        AutomationVersion {
            version: next_ver.clone(),
            date: Utc::now().format("%b %d, %Y").to_string(),
            note: req.note.unwrap_or_else(|| "Updated automation rule".into()),
            sha256: Uuid::new_v4().simple().to_string()[..12].to_string(),
        },
    );
    let py = req.python_preview.unwrap_or(cur_py);

    sqlx::query(
        "UPDATE automations SET name = ?, vendor = ?, folder_id = ?, active = ?, current_version = ?, plain_summary = ?, checks_summary_json = ?, versions_json = ?, python_preview = ? WHERE id = ?",
    )
    .bind(&name)
    .bind(&vendor)
    .bind(&folder_id)
    .bind(if active { 1_i64 } else { 0_i64 })
    .bind(&next_ver)
    .bind(&summary)
    .bind(&checks_json)
    .bind(serde_json::to_string(&versions)?)
    .bind(&py)
    .bind(&id)
    .execute(&mut *tx)
    .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Updated automation \"{name}\" to {next_ver}"),
        "Saved new versioned checkpoint.",
        "automation",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "automation_updated",
        Some(id),
        format!("Updated {name} to {next_ver}"),
    ));
    Ok(Json(json!({ "ok": true, "currentVersion": next_ver })))
}

pub async fn rollback_automation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<RollbackAutomationRequest>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let mut tx = state.pool.begin().await?;
    let cur: Option<(String, String)> =
        sqlx::query_as("SELECT name, versions_json FROM automations WHERE id = ?")
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((name, versions_json)) = cur else {
        return Err(ApiError::NotFound("Automation not found".to_string()));
    };

    let mut versions: Vec<AutomationVersion> = serde_json::from_str(&versions_json)?;
    if versions.len() < 2 {
        return Err(ApiError::Conflict(
            "No previous checkpoint version available to roll back".to_string(),
        ));
    }
    let target = if let Some(v) = req.version.as_deref() {
        versions
            .iter()
            .find(|x| x.version == v)
            .cloned()
            .ok_or_else(|| ApiError::NotFound(format!("Version {v} not found")))?
    } else {
        versions[1].clone()
    };

    versions.retain(|v| v.version != target.version);
    versions.insert(0, target.clone());

    sqlx::query("UPDATE automations SET current_version = ?, versions_json = ? WHERE id = ?")
        .bind(&target.version)
        .bind(serde_json::to_string(&versions)?)
        .bind(&id)
        .execute(&mut *tx)
        .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Rolled back \"{name}\" to {}", target.version),
        &format!("Restored checkpoint sha256 {}.", target.sha256),
        "automation",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "automation_updated",
        Some(id),
        format!("Rolled back {name} to {}", target.version),
    ));
    Ok(Json(
        json!({ "ok": true, "currentVersion": target.version }),
    ))
}

pub async fn delete_automation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let mut tx = state.pool.begin().await?;
    let name: Option<(String,)> = sqlx::query_as("SELECT name FROM automations WHERE id = ?")
        .bind(&id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some((name,)) = name else {
        return Err(ApiError::NotFound("Automation not found".to_string()));
    };

    sqlx::query("DELETE FROM automations WHERE id = ?")
        .bind(&id)
        .execute(&mut *tx)
        .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Deleted automation \"{name}\""),
        "Future files from this vendor will run in compile review mode.",
        "automation",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "automation_updated",
        Some(id),
        format!("Deleted automation {name}"),
    ));
    Ok(Json(json!({ "ok": true })))
}
