use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use chrono::Utc;
use rust_decimal::Decimal;
use serde_json::{json, Value};

use crate::{
    auth::resolve_auth,
    db::append_activity_tx,
    error::ApiError,
    events::ServerEvent,
    models::{decimal_to_cents, InvoiceStatusRequest, LineItem, PatchInvoiceRequest},
    AppState,
};

type InvoiceEditRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    i64,
    i64,
    i64,
    String,
);

pub async fn patch_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<PatchInvoiceRequest>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let mut tx = state.pool.begin().await?;
    let cur: Option<InvoiceEditRow> =
        sqlx::query_as(
            "SELECT status, invoice_number, vendor, vendor_email, due_date, iban_last4, subtotal_cents, tax_cents, total_cents, line_items_json FROM invoices WHERE id = ?",
        )
        .bind(&id)
        .fetch_optional(&mut *tx)
        .await?;

    let Some((
        status,
        cur_inv_no,
        cur_vendor,
        cur_vendor_email,
        cur_due,
        cur_iban,
        cur_sub,
        cur_tax,
        cur_total,
        cur_items_json,
    )) = cur
    else {
        return Err(ApiError::NotFound("Invoice not found".to_string()));
    };

    if status != "needs_review" {
        return Err(ApiError::Conflict(
            "Only pending invoices (needs_review) can be edited directly. Reopen an approved invoice first.".to_string(),
        ));
    }

    let inv_no = req.invoice_number.unwrap_or(cur_inv_no);
    let vendor = req.vendor.unwrap_or(cur_vendor);
    let vendor_email = req.vendor_email.unwrap_or(cur_vendor_email);
    let due_date = req.due_date.unwrap_or(cur_due);
    let iban_last4 = req.iban_last4.unwrap_or(cur_iban);

    let (sub_cents, tax_cents, total_cents, items_json) = if let Some(items) = req.line_items {
        let computed_sub: Decimal = items
            .iter()
            .fold(Decimal::ZERO, |acc, item| acc + item.qty * item.unit_price);
        let sub_c = decimal_to_cents(computed_sub);
        let tax_c = req.tax.map(decimal_to_cents).unwrap_or(cur_tax);
        let total_c = sub_c + tax_c;
        let normalized: Vec<LineItem> = items
            .into_iter()
            .map(|it| LineItem {
                amount: (it.qty * it.unit_price).round_dp(2),
                ..it
            })
            .collect();
        (sub_c, tax_c, total_c, serde_json::to_string(&normalized)?)
    } else {
        let sub_c = req.subtotal.map(decimal_to_cents).unwrap_or(cur_sub);
        let tax_c = req.tax.map(decimal_to_cents).unwrap_or(cur_tax);
        let total_c = req.total.map(decimal_to_cents).unwrap_or(cur_total);
        (sub_c, tax_c, total_c, cur_items_json)
    };

    sqlx::query(
        "UPDATE invoices SET invoice_number = ?, vendor = ?, vendor_email = ?, due_date = ?, iban_last4 = ?, subtotal_cents = ?, tax_cents = ?, total_cents = ?, line_items_json = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&inv_no)
    .bind(&vendor)
    .bind(&vendor_email)
    .bind(&due_date)
    .bind(&iban_last4)
    .bind(sub_cents)
    .bind(tax_cents)
    .bind(total_cents)
    .bind(&items_json)
    .bind(Utc::now().to_rfc3339())
    .bind(&id)
    .execute(&mut *tx)
    .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Edited pending invoice {inv_no}"),
        &format!(
            "Updated fields for {vendor}. Exact total: ${}.",
            crate::models::cents_to_decimal_string(total_cents)
        ),
        "review",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "invoice_updated",
        Some(id),
        format!("Updated invoice {inv_no}"),
    ));
    Ok(Json(json!({ "ok": true })))
}

pub async fn approve_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let mut tx = state.pool.begin().await?;
    let cur: Option<(String, String, String, i64)> = sqlx::query_as(
        "SELECT status, invoice_number, vendor, total_cents FROM invoices WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&mut *tx)
    .await?;

    let Some((status, inv_no, vendor, total_cents)) = cur else {
        return Err(ApiError::NotFound("Invoice not found".to_string()));
    };
    if status != "needs_review" {
        return Err(ApiError::Conflict(format!(
            "Cannot approve invoice in status '{status}'. Only needs_review invoices can be approved."
        )));
    }

    sqlx::query(
        "UPDATE invoices SET status = 'approved', headline_note = ?, updated_at = ? WHERE id = ?",
    )
    .bind(format!("Approved by {}", auth.name))
    .bind(Utc::now().to_rfc3339())
    .bind(&id)
    .execute(&mut *tx)
    .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Approved {inv_no} ({vendor})"),
        &format!(
            "${} added to Approved Ledger.",
            crate::models::cents_to_decimal_string(total_cents)
        ),
        "approved",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "invoice_approved",
        Some(id),
        format!("Approved {inv_no}"),
    ));
    Ok(Json(json!({ "ok": true, "status": "approved" })))
}

pub async fn transition_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<InvoiceStatusRequest>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let target = req.status.trim();
    let mut tx = state.pool.begin().await?;
    let cur: Option<(String, String, String)> =
        sqlx::query_as("SELECT status, invoice_number, file_name FROM invoices WHERE id = ?")
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((current, inv_no, file_name)) = cur else {
        return Err(ApiError::NotFound("Invoice not found".to_string()));
    };

    let allowed = matches!(
        (current.as_str(), target),
        ("approved", "needs_review") | ("needs_review", "blocked") | ("blocked", "needs_review")
    );
    if !allowed {
        return Err(ApiError::Conflict(format!(
            "Invalid invoice transition from '{current}' to '{target}'"
        )));
    }

    let reason = req
        .reason
        .unwrap_or_else(|| match (current.as_str(), target) {
            ("approved", "needs_review") => "Reopened for manual correction".to_string(),
            ("needs_review", "blocked") => "Flagged manually during review".to_string(),
            _ => "Released from Blocked Files for manual review".to_string(),
        });

    sqlx::query("UPDATE invoices SET status = ?, headline_note = ?, updated_at = ? WHERE id = ?")
        .bind(target)
        .bind(&reason)
        .bind(Utc::now().to_rfc3339())
        .bind(&id)
        .execute(&mut *tx)
        .await?;

    let category = match target {
        "blocked" => "blocked",
        _ => "review",
    };
    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Moved {inv_no} ({file_name}) from {current} to {target}"),
        &reason,
        category,
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "invoice_status_changed",
        Some(id),
        format!("{inv_no} -> {target}"),
    ));
    Ok(Json(json!({ "ok": true, "status": target })))
}

pub async fn delete_blocked(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_review()?;

    let mut tx = state.pool.begin().await?;
    let cur: Option<(String, String)> =
        sqlx::query_as("SELECT status, file_name FROM invoices WHERE id = ?")
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((status, file_name)) = cur else {
        return Err(ApiError::NotFound("File not found".to_string()));
    };

    if status != "blocked" {
        return Err(ApiError::Conflict(
            "Only blocked files may be deleted. Approved and pending invoices are protected."
                .to_string(),
        ));
    }

    sqlx::query("DELETE FROM invoices WHERE id = ?")
        .bind(&id)
        .execute(&mut *tx)
        .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Deleted blocked file {file_name}"),
        "Removed safely from Blocked Files. Approved Ledger was never modified.",
        "blocked",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "blocked_deleted",
        Some(id),
        format!("Removed blocked file {file_name}"),
    ));
    Ok(Json(json!({ "ok": true })))
}
