pub mod auth;
pub mod config;
pub mod connectors;
pub mod db;
pub mod error;
pub mod events;
pub mod models;
pub mod routes;
pub mod scanner;
pub mod sprites;

use axum::{
    extract::{DefaultBodyLimit, State},
    http::{header, HeaderValue, Method},
    routing::{delete, get, patch, post},
    Json, Router,
};
use serde_json::Value;
use sqlx::SqlitePool;
use std::sync::Arc;
use tower_http::{
    compression::CompressionLayer,
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
    trace::TraceLayer,
};

use crate::{
    config::AppConfig,
    connectors::{box_connector::BoxConnector, ConnectorRegistry},
    events::EventBus,
    sprites::TwoSpriteOrchestrator,
};

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: AppConfig,
    pub events: EventBus,
    pub connectors: ConnectorRegistry,
    pub orchestrator: TwoSpriteOrchestrator,
}

impl AppState {
    pub fn build(pool: SqlitePool, config: AppConfig) -> Self {
        let mut connectors = ConnectorRegistry::new();
        connectors.register(Arc::new(BoxConnector::from_config(&config)));
        let events = EventBus::new(128);
        let orchestrator = TwoSpriteOrchestrator::from_config(&config, events.clone());
        Self {
            pool,
            config,
            events,
            connectors,
            orchestrator,
        }
    }
}

async fn sprites_status(State(state): State<AppState>) -> Json<Value> {
    Json(state.orchestrator.status_summary().await)
}

pub fn build_router(state: AppState) -> Router {
    let allowed_origins: Vec<HeaderValue> = state
        .config
        .allowed_origins
        .iter()
        .filter_map(|o| HeaderValue::from_str(o).ok())
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(allowed_origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            header::AUTHORIZATION,
            header::HeaderName::from_static("x-dropsprite-role"),
        ])
        .allow_credentials(true);

    let mut router = Router::new()
        .route("/healthz", get(routes::health::healthz))
        .route("/api/v1/sprites/status", get(sprites_status))
        .route("/api/v1/events", get(events::sse_events))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/logout", post(auth::logout))
        .route("/api/v1/auth/me", get(auth::me))
        .route("/api/v1/workspace", get(routes::workspace::get_workspace))
        .route(
            "/api/v1/workspace/profile",
            patch(routes::workspace::update_profile),
        )
        .route(
            "/api/v1/sandbox/reset",
            post(routes::workspace::reset_sandbox),
        )
        .route(
            "/api/v1/team-members",
            get(routes::team::list_team).post(routes::team::create_member),
        )
        .route(
            "/api/v1/team-members/{id}",
            patch(routes::team::update_member).delete(routes::team::delete_member),
        )
        .route(
            "/api/v1/folders",
            get(routes::folders::list_folders).post(routes::folders::create_folder),
        )
        .route(
            "/api/v1/folders/{id}",
            patch(routes::folders::update_folder).delete(routes::folders::delete_folder),
        )
        .route(
            "/api/v1/folders/{id}/rules",
            patch(routes::folders::update_folder_rules),
        )
        .route(
            "/api/v1/folders/{id}/upload",
            post(routes::folders::upload_to_folder),
        )
        .route(
            "/api/v1/invoices/{id}",
            patch(routes::invoices::patch_invoice),
        )
        .route(
            "/api/v1/invoices/{id}/approve",
            post(routes::invoices::approve_invoice),
        )
        .route(
            "/api/v1/invoices/{id}/status",
            post(routes::invoices::transition_status),
        )
        .route(
            "/api/v1/blocked/{id}",
            delete(routes::invoices::delete_blocked),
        )
        .route(
            "/api/v1/automations",
            get(routes::automations::list_automations).post(routes::automations::create_automation),
        )
        .route(
            "/api/v1/automations/{id}",
            patch(routes::automations::update_automation)
                .delete(routes::automations::delete_automation),
        )
        .route(
            "/api/v1/automations/{id}/rollback",
            post(routes::automations::rollback_automation),
        )
        .route("/api/v1/activity", get(routes::activity::list_activity))
        .route(
            "/api/v1/exports/ledger.csv",
            get(routes::exports::export_ledger_csv),
        )
        .route(
            "/api/v1/exports/audit.csv",
            get(routes::exports::export_audit_csv),
        )
        .route("/webhooks/box", post(routes::webhooks::box_webhook));

    if let Some(ref static_dir) = state.config.static_dir {
        let index_path = format!("{static_dir}/index.html");
        let serve = ServeDir::new(static_dir).not_found_service(ServeFile::new(index_path));
        router = router.fallback_service(serve);
    }

    router
        .layer(DefaultBodyLimit::max(16 * 1024 * 1024))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .with_state(state)
}
