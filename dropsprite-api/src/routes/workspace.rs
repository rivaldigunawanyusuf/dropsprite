use axum::{extract::State, http::HeaderMap, Json};
use chrono::Utc;
use serde_json::{json, Value};

use crate::{
    auth::resolve_auth,
    db::{append_activity_tx, row_cents_to_usd, seed_default_workspace},
    error::ApiError,
    events::ServerEvent,
    models::{
        ActivityEntry, AutomationRule, CheckBadge, FolderRule, InvoiceRecord, InvoiceRegion,
        LineItem, Persona, SmartFolder, TeamMember, TechnicalProof, UpdateProfileRequest,
        WeeklyPoint, WorkspaceSnapshot,
    },
    AppState,
};

#[derive(sqlx::FromRow)]
struct FolderRow {
    id: String,
    name: String,
    provider: String,
    path: String,
    active: i64,
    files_checked: i64,
    blocked_count: i64,
    last_activity: String,
    approval_threshold_cents: i64,
    summary: String,
    rules_json: String,
}

#[derive(sqlx::FromRow)]
struct InvoiceRow {
    id: String,
    invoice_number: String,
    file_name: String,
    file_size: String,
    file_type: String,
    starred: i64,
    owner_initials: String,
    folder_id: String,
    folder_name: String,
    vendor: String,
    vendor_email: String,
    received_at: String,
    due_date: String,
    subtotal_cents: i64,
    tax_cents: i64,
    total_cents: i64,
    currency: String,
    iban_last4: String,
    previous_iban_last4: Option<String>,
    status: String,
    headline_note: String,
    reason_detail: String,
    suspicious_excerpt: Option<String>,
    is_duplicate_of: Option<String>,
    line_items_json: String,
    checks_json: String,
    regions_json: String,
    technical_proof_json: String,
}

#[derive(sqlx::FromRow)]
struct AutomationRow {
    id: String,
    name: String,
    vendor: String,
    folder_id: String,
    folder_name: String,
    active: i64,
    speed_label: String,
    ai_cost_label: String,
    files_processed: i64,
    last_run: String,
    current_version: String,
    plain_summary: String,
    checks_summary_json: String,
    versions_json: String,
    python_preview: String,
}

#[derive(sqlx::FromRow)]
struct TeamRow {
    id: String,
    name: String,
    initials: String,
    email: String,
    role: String,
    two_factor: i64,
    last_active: String,
}

#[derive(sqlx::FromRow)]
struct ActivityRow {
    id: String,
    timestamp: String,
    actor: String,
    title: String,
    detail: String,
    category: String,
}

pub async fn load_folders(state: &AppState) -> Result<Vec<SmartFolder>, ApiError> {
    let rows: Vec<FolderRow> = sqlx::query_as(
        "SELECT id, name, provider, path, active, files_checked, blocked_count, last_activity, approval_threshold_cents, summary, rules_json FROM folders ORDER BY sort_order ASC, created_at DESC",
    )
    .fetch_all(&state.pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let rules: Vec<FolderRule> = serde_json::from_str(&r.rules_json)?;
        out.push(SmartFolder {
            id: r.id,
            name: r.name,
            provider: r.provider,
            path: r.path,
            active: r.active != 0,
            files_checked: r.files_checked,
            blocked_count: r.blocked_count,
            last_activity: r.last_activity,
            approval_threshold_usd: row_cents_to_usd(r.approval_threshold_cents),
            summary: r.summary,
            rules,
        });
    }
    Ok(out)
}

pub async fn load_invoices(state: &AppState) -> Result<Vec<InvoiceRecord>, ApiError> {
    let rows: Vec<InvoiceRow> = sqlx::query_as(
        "SELECT id, invoice_number, file_name, file_size, file_type, starred, owner_initials, folder_id, folder_name, vendor, vendor_email, received_at, due_date, subtotal_cents, tax_cents, total_cents, currency, iban_last4, previous_iban_last4, status, headline_note, reason_detail, suspicious_excerpt, is_duplicate_of, line_items_json, checks_json, regions_json, technical_proof_json FROM invoices ORDER BY sort_order ASC, created_at DESC",
    )
    .fetch_all(&state.pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let line_items: Vec<LineItem> = serde_json::from_str(&r.line_items_json)?;
        let checks: Vec<CheckBadge> = serde_json::from_str(&r.checks_json)?;
        let regions: Vec<InvoiceRegion> = serde_json::from_str(&r.regions_json)?;
        let technical_proof: TechnicalProof = serde_json::from_str(&r.technical_proof_json)?;
        out.push(InvoiceRecord {
            id: r.id,
            invoice_number: r.invoice_number,
            file_name: r.file_name,
            file_size: r.file_size,
            file_type: r.file_type,
            starred: r.starred != 0,
            owner_initials: r.owner_initials,
            folder_id: r.folder_id,
            folder_name: r.folder_name,
            vendor: r.vendor,
            vendor_email: r.vendor_email,
            received_at: r.received_at,
            due_date: r.due_date,
            subtotal: row_cents_to_usd(r.subtotal_cents),
            tax: row_cents_to_usd(r.tax_cents),
            total: row_cents_to_usd(r.total_cents),
            currency: r.currency,
            iban_last4: r.iban_last4,
            previous_iban_last4: r.previous_iban_last4,
            status: r.status,
            headline_note: r.headline_note,
            reason_detail: r.reason_detail,
            suspicious_excerpt: r.suspicious_excerpt,
            is_duplicate_of: r.is_duplicate_of,
            line_items,
            checks,
            regions,
            technical_proof,
        });
    }
    Ok(out)
}

pub async fn load_automations(state: &AppState) -> Result<Vec<AutomationRule>, ApiError> {
    let rows: Vec<AutomationRow> = sqlx::query_as(
        "SELECT id, name, vendor, folder_id, folder_name, active, speed_label, ai_cost_label, files_processed, last_run, current_version, plain_summary, checks_summary_json, versions_json, python_preview FROM automations ORDER BY sort_order ASC, created_at DESC",
    )
    .fetch_all(&state.pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        out.push(AutomationRule {
            id: r.id,
            name: r.name,
            vendor: r.vendor,
            folder_id: r.folder_id,
            folder_name: r.folder_name,
            active: r.active != 0,
            speed_label: r.speed_label,
            ai_cost_label: r.ai_cost_label,
            files_processed: r.files_processed,
            last_run: r.last_run,
            current_version: r.current_version,
            plain_summary: r.plain_summary,
            checks_summary: serde_json::from_str(&r.checks_summary_json)?,
            versions: serde_json::from_str(&r.versions_json)?,
            python_preview: r.python_preview,
        });
    }
    Ok(out)
}

pub async fn load_team(state: &AppState) -> Result<Vec<TeamMember>, ApiError> {
    let rows: Vec<TeamRow> = sqlx::query_as(
        "SELECT id, name, initials, email, role, two_factor, last_active FROM team_members ORDER BY created_at ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| TeamMember {
            id: r.id,
            name: r.name,
            initials: r.initials,
            email: r.email,
            role: r.role,
            two_factor: r.two_factor != 0,
            last_active: r.last_active,
        })
        .collect())
}

pub async fn load_activity(state: &AppState) -> Result<Vec<ActivityEntry>, ApiError> {
    let rows: Vec<ActivityRow> = sqlx::query_as(
        "SELECT id, timestamp, actor, title, detail, category FROM activity_log ORDER BY seq DESC LIMIT 200",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| ActivityEntry {
            id: r.id,
            timestamp: r.timestamp,
            actor: r.actor,
            title: r.title,
            detail: r.detail,
            category: r.category,
        })
        .collect())
}

pub async fn get_workspace(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceSnapshot>, ApiError> {
    let _auth = resolve_auth(&state, &headers).await?;
    let meta: (String, String, i64, i64, String) = sqlx::query_as(
        "SELECT personas_json, active_persona_id, is_authenticated, developer_view, weekly_stats_json FROM workspace_meta WHERE id = 1",
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound("Workspace not initialized".to_string()))?;

    let personas: Vec<Persona> = serde_json::from_str(&meta.0)?;
    let weekly_stats: Vec<WeeklyPoint> = serde_json::from_str(&meta.4)?;
    Ok(Json(WorkspaceSnapshot {
        personas,
        active_persona_id: meta.1,
        is_authenticated: meta.2 != 0,
        developer_view: meta.3 != 0,
        folders: load_folders(&state).await?,
        invoices: load_invoices(&state).await?,
        automations: load_automations(&state).await?,
        weekly_stats,
        team_members: load_team(&state).await?,
        activity_log: load_activity(&state).await?,
    }))
}

pub async fn update_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<UpdateProfileRequest>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_owner()?;

    let mut tx = state.pool.begin().await?;
    let meta: (String, String, i64) = sqlx::query_as(
        "SELECT personas_json, active_persona_id, developer_view FROM workspace_meta WHERE id = 1",
    )
    .fetch_one(&mut *tx)
    .await?;

    let mut personas: Vec<Persona> = serde_json::from_str(&meta.0)?;
    let dev_view = req.developer_view.unwrap_or(meta.2 != 0);
    if let Some(p) = personas.iter_mut().find(|p| p.id == meta.1) {
        if let Some(name) = req.name.filter(|s| !s.trim().is_empty()) {
            p.name = name.trim().to_string();
        }
        if let Some(role) = req.role.filter(|s| !s.trim().is_empty()) {
            p.role = role.trim().to_string();
        }
        if let Some(company) = req.company.filter(|s| !s.trim().is_empty()) {
            p.company = company.trim().to_string();
        }
        if let Some(email) = req.email.filter(|s| !s.trim().is_empty()) {
            p.email = email.trim().to_string();
        }
        if let Some(ws) = req.workspace_name.filter(|s| !s.trim().is_empty()) {
            p.workspace_name = ws.trim().to_string();
        }
    }

    sqlx::query(
        "UPDATE workspace_meta SET personas_json = ?, developer_view = ?, updated_at = ? WHERE id = 1",
    )
    .bind(serde_json::to_string(&personas)?)
    .bind(if dev_view { 1_i64 } else { 0_i64 })
    .bind(Utc::now().to_rfc3339())
    .execute(&mut *tx)
    .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        "Updated workspace profile",
        "Saved organization profile preferences.",
        "folder",
    )
    .await?;

    tx.commit().await?;
    state.events.publish(ServerEvent::new(
        "workspace_updated",
        None,
        "Workspace profile updated",
    ));
    Ok(Json(json!({ "ok": true, "developerView": dev_view })))
}

pub async fn reset_sandbox(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    if !state.config.sandbox_mode {
        return Err(ApiError::Forbidden(
            "Sandbox reset is disabled outside SANDBOX_MODE".to_string(),
        ));
    }
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_owner()?;

    // Never deletes from activity_log (immutable append-only triggers enforced by SQLite).
    seed_default_workspace(&state.pool, false)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let mut tx = state.pool.begin().await?;
    append_activity_tx(
        &mut tx,
        &auth.name,
        "Reset sandbox workspace",
        "Restored synthetic demo invoices, folders, team, and automations. Audit log remained append-only.",
        "folder",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "sandbox_reset",
        None,
        "Sandbox workspace restored",
    ));
    Ok(Json(json!({ "ok": true })))
}
