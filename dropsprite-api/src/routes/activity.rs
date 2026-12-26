use axum::{extract::State, http::HeaderMap, Json};

use crate::{
    auth::resolve_auth, error::ApiError, models::ActivityEntry, routes::workspace::load_activity,
    AppState,
};

/// Strictly read-only endpoint. Activity Log is append-only (enforced by SQLite triggers).
pub async fn list_activity(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<ActivityEntry>>, ApiError> {
    let _auth = resolve_auth(&state, &headers).await?;
    Ok(Json(load_activity(&state).await?))
}
