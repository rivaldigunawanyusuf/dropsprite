use chrono::Utc;
use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
    SqlitePool,
};
use std::str::FromStr;
use std::time::Duration;
use uuid::Uuid;

use crate::error::ApiError;
use crate::models::{cents_to_f64_json, f64_seed_to_cents, ActivityEntry, WorkspaceSnapshot};

const DEFAULT_WORKSPACE_JSON: &str =
    include_str!("../../dropsprite-app/src/lib/data/defaultWorkspace.json");

pub async fn init_pool(database_url: &str, sandbox_mode: bool) -> anyhow::Result<SqlitePool> {
    let opts = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(opts)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    if sandbox_mode {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM folders")
            .fetch_one(&pool)
            .await?;
        if count.0 == 0 {
            seed_default_workspace(&pool, true).await?;
        }
    }

    Ok(pool)
}

pub async fn seed_default_workspace(
    pool: &SqlitePool,
    include_activity: bool,
) -> anyhow::Result<()> {
    let snapshot: WorkspaceSnapshot = serde_json::from_str(DEFAULT_WORKSPACE_JSON)?;
    let now = Utc::now().to_rfc3339();
    let mut tx = pool.begin().await?;

    sqlx::query(
        "INSERT OR REPLACE INTO workspace_meta (id, personas_json, active_persona_id, is_authenticated, developer_view, weekly_stats_json, updated_at) VALUES (1, ?, ?, ?, ?, ?, ?)",
    )
    .bind(serde_json::to_string(&snapshot.personas)?)
    .bind(&snapshot.active_persona_id)
    .bind(if snapshot.is_authenticated { 1_i64 } else { 0_i64 })
    .bind(if snapshot.developer_view { 1_i64 } else { 0_i64 })
    .bind(serde_json::to_string(&snapshot.weekly_stats)?)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    sqlx::query("DELETE FROM team_members")
        .execute(&mut *tx)
        .await?;
    for tm in &snapshot.team_members {
        sqlx::query(
            "INSERT INTO team_members (id, name, initials, email, role, two_factor, last_active, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&tm.id)
        .bind(&tm.name)
        .bind(&tm.initials)
        .bind(&tm.email)
        .bind(&tm.role)
        .bind(if tm.two_factor { 1_i64 } else { 0_i64 })
        .bind(&tm.last_active)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query("DELETE FROM folders").execute(&mut *tx).await?;
    for (idx, f) in snapshot.folders.iter().enumerate() {
        sqlx::query(
            "INSERT INTO folders (id, name, provider, path, active, files_checked, blocked_count, last_activity, approval_threshold_cents, summary, rules_json, sort_order, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&f.id)
        .bind(&f.name)
        .bind(&f.provider)
        .bind(&f.path)
        .bind(if f.active { 1_i64 } else { 0_i64 })
        .bind(f.files_checked)
        .bind(f.blocked_count)
        .bind(&f.last_activity)
        .bind(f64_seed_to_cents(f.approval_threshold_usd))
        .bind(&f.summary)
        .bind(serde_json::to_string(&f.rules)?)
        .bind(idx as i64)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query("DELETE FROM invoices")
        .execute(&mut *tx)
        .await?;
    for (idx, inv) in snapshot.invoices.iter().enumerate() {
        sqlx::query(
            "INSERT INTO invoices (id, invoice_number, file_name, file_size, file_type, starred, owner_initials, folder_id, folder_name, vendor, vendor_email, received_at, due_date, subtotal_cents, tax_cents, total_cents, currency, iban_last4, previous_iban_last4, status, headline_note, reason_detail, suspicious_excerpt, is_duplicate_of, line_items_json, checks_json, regions_json, technical_proof_json, sort_order, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&inv.id)
        .bind(&inv.invoice_number)
        .bind(&inv.file_name)
        .bind(&inv.file_size)
        .bind(&inv.file_type)
        .bind(if inv.starred { 1_i64 } else { 0_i64 })
        .bind(&inv.owner_initials)
        .bind(&inv.folder_id)
        .bind(&inv.folder_name)
        .bind(&inv.vendor)
        .bind(&inv.vendor_email)
        .bind(&inv.received_at)
        .bind(&inv.due_date)
        .bind(f64_seed_to_cents(inv.subtotal))
        .bind(f64_seed_to_cents(inv.tax))
        .bind(f64_seed_to_cents(inv.total))
        .bind(&inv.currency)
        .bind(&inv.iban_last4)
        .bind(&inv.previous_iban_last4)
        .bind(&inv.status)
        .bind(&inv.headline_note)
        .bind(&inv.reason_detail)
        .bind(&inv.suspicious_excerpt)
        .bind(&inv.is_duplicate_of)
        .bind(serde_json::to_string(&inv.line_items)?)
        .bind(serde_json::to_string(&inv.checks)?)
        .bind(serde_json::to_string(&inv.regions)?)
        .bind(serde_json::to_string(&inv.technical_proof)?)
        .bind(idx as i64)
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query("DELETE FROM automations")
        .execute(&mut *tx)
        .await?;
    for (idx, a) in snapshot.automations.iter().enumerate() {
        sqlx::query(
            "INSERT INTO automations (id, name, vendor, folder_id, folder_name, active, speed_label, ai_cost_label, files_processed, last_run, current_version, plain_summary, checks_summary_json, versions_json, python_preview, sort_order, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&a.id)
        .bind(&a.name)
        .bind(&a.vendor)
        .bind(&a.folder_id)
        .bind(&a.folder_name)
        .bind(if a.active { 1_i64 } else { 0_i64 })
        .bind(&a.speed_label)
        .bind(&a.ai_cost_label)
        .bind(a.files_processed)
        .bind(&a.last_run)
        .bind(&a.current_version)
        .bind(&a.plain_summary)
        .bind(serde_json::to_string(&a.checks_summary)?)
        .bind(serde_json::to_string(&a.versions)?)
        .bind(&a.python_preview)
        .bind(idx as i64)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }

    if include_activity {
        // Insert oldest first so DESC seq shows newest first. Never deletes existing rows!
        for entry in snapshot.activity_log.iter().rev() {
            sqlx::query(
                "INSERT OR IGNORE INTO activity_log (id, timestamp, actor, title, detail, category, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&entry.id)
            .bind(&entry.timestamp)
            .bind(&entry.actor)
            .bind(&entry.title)
            .bind(&entry.detail)
            .bind(&entry.category)
            .bind(&now)
            .execute(&mut *tx)
            .await?;
        }
    }

    tx.commit().await?;
    Ok(())
}

pub async fn append_activity_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    actor: &str,
    title: &str,
    detail: &str,
    category: &str,
) -> Result<ActivityEntry, ApiError> {
    let id = format!("act-{}", Uuid::new_v4().simple());
    let ts = Utc::now().format("Just now (%H:%M UTC)").to_string();
    let created_at = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO activity_log (id, timestamp, actor, title, detail, category, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&ts)
    .bind(actor)
    .bind(title)
    .bind(detail)
    .bind(category)
    .bind(&created_at)
    .execute(&mut **tx)
    .await?;

    Ok(ActivityEntry {
        id,
        timestamp: ts,
        actor: actor.to_string(),
        title: title.to_string(),
        detail: detail.to_string(),
        category: category.to_string(),
    })
}

pub fn row_cents_to_usd(cents: i64) -> f64 {
    cents_to_f64_json(cents)
}
