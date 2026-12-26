use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    auth::{resolve_auth, Role},
    db::append_activity_tx,
    error::ApiError,
    events::ServerEvent,
    models::{CreateTeamMemberRequest, TeamMember, UpdateTeamMemberRequest},
    routes::workspace::load_team,
    AppState,
};

fn make_initials(name: &str) -> String {
    let init: String = name
        .split_whitespace()
        .take(2)
        .filter_map(|p| p.chars().next())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if init.is_empty() {
        "TM".to_string()
    } else {
        init
    }
}

pub async fn list_team(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<TeamMember>>, ApiError> {
    let _auth = resolve_auth(&state, &headers).await?;
    Ok(Json(load_team(&state).await?))
}

pub async fn create_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateTeamMemberRequest>,
) -> Result<(StatusCode, Json<TeamMember>), ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_owner()?;

    let name = req.name.trim();
    let email = req.email.trim().to_ascii_lowercase();
    if name.is_empty() || email.is_empty() || !email.contains('@') {
        return Err(ApiError::BadRequest(
            "Valid name and email are required".to_string(),
        ));
    }
    let role = Role::parse(&req.role)?.as_str().to_string();
    let id = format!("tm-{}", &Uuid::new_v4().simple().to_string()[..8]);
    let initials = make_initials(name);
    let now = Utc::now().to_rfc3339();

    let mut tx = state.pool.begin().await?;
    let res = sqlx::query(
        "INSERT INTO team_members (id, name, initials, email, role, two_factor, last_active, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(name)
    .bind(&initials)
    .bind(&email)
    .bind(&role)
    .bind(if req.two_factor { 1_i64 } else { 0_i64 })
    .bind("Invited just now")
    .bind(&now)
    .execute(&mut *tx)
    .await;

    if let Err(err) = res {
        if err.to_string().contains("UNIQUE") {
            return Err(ApiError::Conflict(
                "A team member with this email already exists".to_string(),
            ));
        }
        return Err(ApiError::from_db(err));
    }

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Added team member {name}"),
        &format!("Role: {role} ({email})."),
        "folder",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "team_updated",
        Some(id.clone()),
        format!("Added team member {name}"),
    ));

    Ok((
        StatusCode::CREATED,
        Json(TeamMember {
            id,
            name: name.to_string(),
            initials,
            email,
            role,
            two_factor: req.two_factor,
            last_active: "Invited just now".to_string(),
        }),
    ))
}

pub async fn update_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateTeamMemberRequest>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_owner()?;

    let mut tx = state.pool.begin().await?;
    let existing: Option<(String, String, String, i64)> =
        sqlx::query_as("SELECT name, email, role, two_factor FROM team_members WHERE id = ?")
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await?;

    let Some((cur_name, cur_email, cur_role, cur_2fa)) = existing else {
        return Err(ApiError::NotFound("Team member not found".to_string()));
    };

    let new_role = match req.role {
        Some(r) => Role::parse(&r)?.as_str().to_string(),
        None => cur_role.clone(),
    };

    if cur_role == "Owner" && new_role != "Owner" {
        let owner_count: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM team_members WHERE role = 'Owner'")
                .fetch_one(&mut *tx)
                .await?;
        if owner_count.0 <= 1 {
            return Err(ApiError::Conflict(
                "Cannot demote the last workspace Owner".to_string(),
            ));
        }
    }

    let new_name = req
        .name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(cur_name);
    let new_email = req
        .email
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or(cur_email);
    let new_2fa = req.two_factor.unwrap_or(cur_2fa != 0);
    let new_initials = make_initials(&new_name);

    sqlx::query(
        "UPDATE team_members SET name = ?, initials = ?, email = ?, role = ?, two_factor = ? WHERE id = ?",
    )
    .bind(&new_name)
    .bind(&new_initials)
    .bind(&new_email)
    .bind(&new_role)
    .bind(if new_2fa { 1_i64 } else { 0_i64 })
    .bind(&id)
    .execute(&mut *tx)
    .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Updated team member {new_name}"),
        &format!("Role: {new_role}."),
        "folder",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "team_updated",
        Some(id),
        format!("Updated team member {new_name}"),
    ));
    Ok(Json(json!({ "ok": true })))
}

pub async fn delete_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let auth = resolve_auth(&state, &headers).await?;
    auth.require_owner()?;

    let mut tx = state.pool.begin().await?;
    let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM team_members")
        .fetch_one(&mut *tx)
        .await?;
    if total.0 <= 1 {
        return Err(ApiError::Conflict(
            "Cannot remove the last team member".to_string(),
        ));
    }

    let existing: Option<(String, String)> =
        sqlx::query_as("SELECT name, role FROM team_members WHERE id = ?")
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((name, role)) = existing else {
        return Err(ApiError::NotFound("Team member not found".to_string()));
    };

    if role == "Owner" {
        let owner_count: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM team_members WHERE role = 'Owner'")
                .fetch_one(&mut *tx)
                .await?;
        if owner_count.0 <= 1 {
            return Err(ApiError::Conflict(
                "Cannot remove the last workspace Owner".to_string(),
            ));
        }
    }

    sqlx::query("DELETE FROM team_members WHERE id = ?")
        .bind(&id)
        .execute(&mut *tx)
        .await?;

    append_activity_tx(
        &mut tx,
        &auth.name,
        &format!("Removed team member {name}"),
        &format!("Previous role: {role}."),
        "folder",
    )
    .await?;
    tx.commit().await?;

    state.events.publish(ServerEvent::new(
        "team_updated",
        Some(id),
        format!("Removed team member {name}"),
    ));
    Ok(Json(json!({ "ok": true })))
}
