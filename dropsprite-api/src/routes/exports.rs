use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue},
    response::IntoResponse,
};

use crate::{
    auth::resolve_auth, db::append_activity_tx, error::ApiError, models::cents_to_decimal_string,
    scanner::csv_escape_safe, AppState,
};

type LedgerExportRow = (
    String,
    String,
    String,
    i64,
    i64,
    i64,
    String,
    String,
    String,
);

pub async fn export_ledger_csv(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;

    let rows: Vec<LedgerExportRow> = sqlx::query_as(
        "SELECT invoice_number, vendor, file_name, subtotal_cents, tax_cents, total_cents, currency, iban_last4, due_date FROM invoices WHERE status = 'approved' ORDER BY created_at DESC",
    )
    .fetch_all(&state.pool)
    .await?;

    let mut csv = String::from(
        "invoice_number,vendor,file_name,subtotal,tax,total,currency,iban_last4,due_date\n",
    );
    for (inv_no, vendor, file_name, sub_c, tax_c, tot_c, cur, iban, due) in rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{}\n",
            csv_escape_safe(&inv_no),
            csv_escape_safe(&vendor),
            csv_escape_safe(&file_name),
            csv_escape_safe(&cents_to_decimal_string(sub_c)),
            csv_escape_safe(&cents_to_decimal_string(tax_c)),
            csv_escape_safe(&cents_to_decimal_string(tot_c)),
            csv_escape_safe(&cur),
            csv_escape_safe(&iban),
            csv_escape_safe(&due),
        ));
    }

    let mut tx = state.pool.begin().await?;
    append_activity_tx(
        &mut tx,
        &auth.name,
        "Exported Approved Ledger CSV",
        "Downloaded formula-neutralized Approved Ledger CSV.",
        "export",
    )
    .await?;
    tx.commit().await?;

    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    resp_headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"dropsprite-approved-ledger.csv\""),
    );
    Ok((resp_headers, csv))
}

pub async fn export_audit_csv(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    let _auth = resolve_auth(&state, &headers).await?;

    let rows: Vec<(String, String, String, String, String, String)> = sqlx::query_as(
        "SELECT id, timestamp, actor, category, title, detail FROM activity_log ORDER BY seq DESC",
    )
    .fetch_all(&state.pool)
    .await?;

    let mut csv = String::from("id,timestamp,actor,category,title,detail\n");
    for (id, ts, actor, cat, title, detail) in rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{}\n",
            csv_escape_safe(&id),
            csv_escape_safe(&ts),
            csv_escape_safe(&actor),
            csv_escape_safe(&cat),
            csv_escape_safe(&title),
            csv_escape_safe(&detail),
        ));
    }

    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    resp_headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"dropsprite-audit-log.csv\""),
    );
    Ok((resp_headers, csv))
}
