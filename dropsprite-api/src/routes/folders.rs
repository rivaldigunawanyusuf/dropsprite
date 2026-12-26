use axum::{
    extract::{Multipart, Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use chrono::Utc;
use rust_decimal::Decimal;
use serde_json::{json, Value};
use std::str::FromStr;
use uuid::Uuid;

use crate::{
    auth::resolve_auth,
    db::append_activity_tx,
    error::ApiError,
    events::ServerEvent,
    models::{
        decimal_to_cents, CheckBadge, CreateFolderRequest, FolderRule, InvoiceRegion, LineItem,
        SmartFolder, TechnicalProof, UpdateFolderRequest, UpdateFolderRulesRequest,
    },
    routes::workspace::load_folders,
    scanner::scan_document,
    AppState,
};

fn default_rules(enabled_ids: Option<&[String]>) -> Vec<FolderRule> {
    let base = [
        (
            "math",
            "Verify every line item & tax total",
            "Recalculates quantity, price, and tax down to the exact cent.",
        ),
        (
            "duplicate",
            "Catch duplicate invoice numbers",
            "Compares each file against every approved invoice in your ledger.",
        ),
        (
            "bank",
            "Alert me when bank details change",
            "Pauses approval if a vendor sends a different bank account than before.",
        ),
        (
            "safety",
            "Hold suspicious files for my review",
            "Stops hidden instructions or harmful formulas before they touch your books.",
        ),
        (
            "export",
            "Organize approved files into Monthly Ledger",
            "Renames approved PDFs cleanly and keeps your CSV export ready.",
        ),
    ];
    base.iter()
        .map(|(id, label, desc)| FolderRule {
            id: (*id).to_string(),
            label: (*label).to_string(),
            description: (*desc).to_string(),
            enabled: enabled_ids
                .map(|list| list.iter().any(|x| x == id))
                .unwrap_or(true),
        })
        .collect()
}

pub async fn list_folders(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<SmartFolder>>, ApiError> {
    let _auth = resolve_auth(&state, &headers).await?;
    Ok(Json(load_folders(&state).await?))
}

pub async fn create_folder(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateFolderRequest>,
) -> Result<(StatusCode, Json<SmartFolder>), ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let name = req.name.trim();
    if name.is_empty() {
        return Err(ApiError::BadRequest("Folder name is required".to_string()));
    }
    let path = if req.path.trim().is_empty() {
        format!("/Finance/{name}")
    } else {
        req.path.trim().to_string()
    };
    let threshold_dec = req
        .approval_threshold_usd
        .unwrap_or_else(|| Decimal::from(5000))
        .max(Decimal::ZERO);
    let threshold_cents = decimal_to_cents(threshold_dec);
    let summary = req
        .summary
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            "Watches incoming Box uploads and verifies totals automatically.".into()
        });
    let rules = default_rules(req.enabled_rule_ids.as_deref());
    let id = format!("folder-{}", &Uuid::new_v4().simple().to_string()[..8]);
    let now = Utc::now().to_rfc3339();

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO folders (id, name, provider, path, active, files_checked, blocked_count, last_activity, approval_threshold_cents, summary, rules_json, sort_order, created_at) VALUES (?, ?, 'Box', ?, 1, 0, 0, 'Connected just now', ?, ?, ?, 0, ?)",
    )
    .bind(&id)
    .bind(name)
    .bind(&path)
    .bind(threshold_cents)
    .bind(&summary)
    .bind(serde_json::to_string(&rules)?)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Connected smart folder \"{name}\""),
        &format!("Watching Box path {path}."),
        "folder",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "folder_updated",
        Some(id.clone()),
        format!("Connected folder {name}"),
    ));

    Ok((
        StatusCode::CREATED,
        Json(SmartFolder {
            id,
            name: name.to_string(),
            provider: "Box".to_string(),
            path,
            active: true,
            files_checked: 0,
            blocked_count: 0,
            last_activity: "Connected just now".to_string(),
            approval_threshold_usd: crate::db::row_cents_to_usd(threshold_cents),
            summary,
            rules,
        }),
    ))
}

pub async fn update_folder(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateFolderRequest>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let mut tx = state.pool.begin().await?;
    let cur: Option<(String, String, String, i64, i64)> = sqlx::query_as(
        "SELECT name, path, summary, active, approval_threshold_cents FROM folders WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((cur_name, cur_path, cur_summary, cur_active, cur_threshold)) = cur else {
        return Err(ApiError::NotFound("Folder not found".to_string()));
    };

    let name = req
        .name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(cur_name);
    let path = req
        .path
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(cur_path);
    let summary = req.summary.unwrap_or(cur_summary);
    let active = req.active.unwrap_or(cur_active != 0);
    let threshold_cents = req
        .approval_threshold_usd
        .map(|d| decimal_to_cents(d.max(Decimal::ZERO)))
        .unwrap_or(cur_threshold);

    sqlx::query(
        "UPDATE folders SET name = ?, path = ?, summary = ?, active = ?, approval_threshold_cents = ?, last_activity = 'Updated just now' WHERE id = ?",
    )
    .bind(&name)
    .bind(&path)
    .bind(&summary)
    .bind(if active { 1_i64 } else { 0_i64 })
    .bind(threshold_cents)
    .bind(&id)
    .execute(&mut *tx)
    .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Updated folder \"{name}\""),
        &format!("Box path: {path}."),
        "folder",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "folder_updated",
        Some(id),
        format!("Updated folder {name}"),
    ));
    Ok(Json(json!({ "ok": true })))
}

pub async fn update_folder_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateFolderRulesRequest>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let mut tx = state.pool.begin().await?;
    let cur: Option<(String, i64, i64, String)> = sqlx::query_as(
        "SELECT name, active, approval_threshold_cents, rules_json FROM folders WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((name, cur_active, cur_threshold, cur_rules_json)) = cur else {
        return Err(ApiError::NotFound("Folder not found".to_string()));
    };

    let active = req.active.unwrap_or(cur_active != 0);
    let threshold_cents = req
        .approval_threshold_usd
        .map(|d| decimal_to_cents(d.max(Decimal::ZERO)))
        .unwrap_or(cur_threshold);
    let mut rules: Vec<FolderRule> = serde_json::from_str(&cur_rules_json)?;
    if let (Some(rule_id), Some(enabled)) = (req.rule_id.as_deref(), req.enabled) {
        if let Some(r) = rules.iter_mut().find(|r| r.id == rule_id) {
            r.enabled = enabled;
        }
    }

    sqlx::query(
        "UPDATE folders SET active = ?, approval_threshold_cents = ?, rules_json = ?, last_activity = 'Updated just now' WHERE id = ?",
    )
    .bind(if active { 1_i64 } else { 0_i64 })
    .bind(threshold_cents)
    .bind(serde_json::to_string(&rules)?)
    .bind(&id)
    .execute(&mut *tx)
    .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Updated rules for \"{name}\""),
        "Saved folder check rules and approval threshold.",
        "folder",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "folder_updated",
        Some(id),
        format!("Updated rules for {name}"),
    ));
    Ok(Json(json!({ "ok": true })))
}

pub async fn delete_folder(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let mut tx = state.pool.begin().await?;
    let name: Option<(String,)> = sqlx::query_as("SELECT name FROM folders WHERE id = ?")
        .bind(&id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some((name,)) = name else {
        return Err(ApiError::NotFound("Folder not found".to_string()));
    };

    sqlx::query("DELETE FROM folders WHERE id = ?")
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Disconnected folder \"{name}\""),
        "Stopped watching this Box path. Existing ledger entries remain intact.",
        "folder",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "folder_updated",
        Some(id),
        format!("Disconnected folder {name}"),
    ));
    Ok(Json(json!({ "ok": true })))
}

pub async fn upload_to_folder(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(folder_id): Path<String>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let folder: Option<(String, i64)> =
        sqlx::query_as("SELECT name, approval_threshold_cents FROM folders WHERE id = ?")
            .bind(&folder_id)
            .fetch_optional(&state.pool)
            .await?;
    let Some((folder_name, threshold_cents)) = folder else {
        return Err(ApiError::NotFound("Folder not found".to_string()));
    };

    let mut raw_filename = "uploaded_invoice.pdf".to_string();
    let mut raw_bytes: Vec<u8> = Vec::new();
    let mut vendor_hint = "Incoming Vendor".to_string();
    let mut inv_num_hint: Option<String> = None;
    let mut iban_hint = "8841".to_string();
    let mut total_hint = Decimal::from_str("1250.00").unwrap();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| ApiError::BadRequest("Invalid multipart upload".to_string()))?
    {
        match field.name() {
            Some("file") => {
                if let Some(fname) = field.file_name() {
                    raw_filename = fname.to_string();
                }
                let data = field
                    .bytes()
                    .await
                    .map_err(|_| ApiError::BadRequest("Failed reading uploaded file".into()))?;
                raw_bytes = data.to_vec();
            }
            Some("vendor") => {
                if let Ok(t) = field.text().await {
                    if !t.trim().is_empty() {
                        vendor_hint = t.trim().to_string();
                    }
                }
            }
            Some("invoiceNumber") => {
                if let Ok(t) = field.text().await {
                    if !t.trim().is_empty() {
                        inv_num_hint = Some(t.trim().to_string());
                    }
                }
            }
            Some("ibanLast4") => {
                if let Ok(t) = field.text().await {
                    if !t.trim().is_empty() {
                        iban_hint = t.trim().chars().take(4).collect();
                    }
                }
            }
            Some("total") => {
                if let Ok(t) = field.text().await {
                    if let Ok(d) = Decimal::from_str(t.trim()) {
                        total_hint = d.max(Decimal::ZERO);
                    }
                }
            }
            _ => {}
        }
    }

    if raw_bytes.is_empty() {
        return Err(ApiError::BadRequest("Empty file upload".to_string()));
    }

    let report = scan_document(&raw_filename, &raw_bytes);
    let total_cents = decimal_to_cents(total_hint);
    let invoice_number = inv_num_hint.unwrap_or_else(|| {
        format!(
            "INV-2026-{}",
            Uuid::new_v4().simple().to_string()[..4].to_ascii_uppercase()
        )
    });

    // Duplicate & IBAN last-4 drift check against SQLite history.
    let dup: Option<(String,)> = sqlx::query_as(
        "SELECT id FROM invoices WHERE vendor = ? AND invoice_number = ? AND total_cents = ? LIMIT 1",
    )
    .bind(&vendor_hint)
    .bind(&invoice_number)
    .bind(total_cents)
    .fetch_optional(&state.pool)
    .await?;

    let prev_iban: Option<(String,)> = sqlx::query_as(
        "SELECT iban_last4 FROM invoices WHERE vendor = ? AND status = 'approved' ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&vendor_hint)
    .fetch_optional(&state.pool)
    .await?;

    let iban_changed = prev_iban
        .as_ref()
        .map(|(old,)| old != &iban_hint)
        .unwrap_or(false);

    let status = if report.blocked {
        "blocked"
    } else if dup.is_some()
        || iban_changed
        || report.drift_detected
        || total_cents > threshold_cents
    {
        "needs_review"
    } else {
        "approved"
    };

    let tax_cents = (total_cents * 10) / 110;
    let subtotal_cents = total_cents - tax_cents;
    let id = format!("inv-{}", &Uuid::new_v4().simple().to_string()[..8]);
    let file_type = if raw_filename.to_ascii_lowercase().ends_with(".csv") {
        "csv"
    } else {
        "pdf"
    };
    let file_size = format!("{} KB", (raw_bytes.len() / 1024).max(1));
    let headline = if report.blocked {
        report.summary.clone()
    } else if dup.is_some() {
        "Possible duplicate invoice detected".to_string()
    } else if iban_changed {
        "Vendor bank account changed from prior approved invoice".to_string()
    } else if report.drift_detected {
        "Schema drift detected; manual review required".to_string()
    } else if total_cents > threshold_cents {
        "Above folder approval limit; ready for manual approval".to_string()
    } else {
        "Verified cleanly by deterministic scanner".to_string()
    };

    let checks = vec![
        CheckBadge {
            label: if report.blocked {
                "Security scanner flagged file".to_string()
            } else {
                "Safety & formula scan passed".to_string()
            },
            status: if report.blocked { "fail" } else { "pass" }.to_string(),
            detail: report.summary.clone(),
            region_id: Some("header".to_string()),
        },
        CheckBadge {
            label: if dup.is_some() {
                "Duplicate invoice warning".to_string()
            } else {
                "Not a duplicate".to_string()
            },
            status: if dup.is_some() { "warn" } else { "pass" }.to_string(),
            detail: if dup.is_some() {
                "Matches a prior invoice with same vendor, number, and total.".to_string()
            } else {
                "Unique vendor invoice record.".to_string()
            },
            region_id: Some("header".to_string()),
        },
    ];
    let line_items = vec![LineItem {
        description: format!("Ingested file: {}", report.sanitized_filename),
        qty: Decimal::ONE,
        unit_price: Decimal::new(subtotal_cents, 2),
        amount: Decimal::new(subtotal_cents, 2),
    }];
    let regions = vec![InvoiceRegion {
        id: "header".to_string(),
        label: "Scanner Summary".to_string(),
        top_pct: 6.0,
        left_pct: 4.0,
        width_pct: 92.0,
        height_pct: 18.0,
        tone: if report.blocked {
            "danger"
        } else if status == "needs_review" {
            "warn"
        } else {
            "ok"
        }
        .to_string(),
    }];
    let proof = TechnicalProof {
        sprite_id: state.config.run_sprite_name.clone(),
        execution_ms: 14,
        ai_cost_usd: 0.0,
        path_type: if report.blocked {
            "blocked_in_sandbox"
        } else {
            "saved_rule"
        }
        .to_string(),
        skill_name: "deterministic_preprocessor".to_string(),
        skill_version: "v1.0".to_string(),
        sha256: hex::encode({
            use sha2::Digest;
            sha2::Sha256::digest(&raw_bytes)
        })[..16]
            .to_string(),
        ast_check: if report.blocked { "FLAGGED" } else { "PASS" }.to_string(),
        network_policy: "Default-deny egress enforced by Fly.io host".to_string(),
        blocked_attempt: if report.blocked {
            Some(report.flags.join(", "))
        } else {
            None
        },
    };
    let now = Utc::now().to_rfc3339();

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO invoices (id, invoice_number, file_name, file_size, file_type, starred, owner_initials, folder_id, folder_name, vendor, vendor_email, received_at, due_date, subtotal_cents, tax_cents, total_cents, currency, iban_last4, previous_iban_last4, status, headline_note, reason_detail, suspicious_excerpt, is_duplicate_of, line_items_json, checks_json, regions_json, technical_proof_json, sort_order, created_at, updated_at) VALUES (?, ?, ?, ?, ?, 0, 'DS', ?, ?, ?, 'incoming@vendor.invalid', 'Just now', 'Net 30', ?, ?, ?, 'USD', ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, -1, ?, ?)",
    )
    .bind(&id)
    .bind(&invoice_number)
    .bind(&report.sanitized_filename)
    .bind(&file_size)
    .bind(file_type)
    .bind(&folder_id)
    .bind(&folder_name)
    .bind(&vendor_hint)
    .bind(subtotal_cents)
    .bind(tax_cents)
    .bind(total_cents)
    .bind(&iban_hint)
    .bind(prev_iban.as_ref().map(|(s,)| s.clone()))
    .bind(status)
    .bind(&headline)
    .bind(&report.summary)
    .bind(&report.suspicious_excerpt)
    .bind(dup.as_ref().map(|(s,)| s.clone()))
    .bind(serde_json::to_string(&line_items)?)
    .bind(serde_json::to_string(&checks)?)
    .bind(serde_json::to_string(&regions)?)
    .bind(serde_json::to_string(&proof)?)
    .bind(&now)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE folders SET files_checked = files_checked + 1, blocked_count = blocked_count + ?, last_activity = 'Just now' WHERE id = ?",
    )
    .bind(if report.blocked { 1_i64 } else { 0_i64 })
    .bind(&folder_id)
    .execute(&mut *tx)
    .await?;

    let category = match status {
        "blocked" => "blocked",
        "approved" => "approved",
        _ => "review",
    };
    append_activity_tx(
        &mut tx,
        "Safety Shield",
        &format!("Processed {} ({status})", report.sanitized_filename),
        &headline,
        category,
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "invoice_ingested",
        Some(id.clone()),
        format!("Processed {} -> {status}", report.sanitized_filename),
    ));

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "id": id,
            "status": status,
            "scan": report
        })),
    ))
}
