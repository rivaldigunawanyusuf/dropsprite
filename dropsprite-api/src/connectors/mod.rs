pub mod box_connector;

use async_trait::async_trait;
use axum::http::HeaderMap;
use bytes::Bytes;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("Missing required signature or timestamp header")]
    MissingHeaders,
    #[error("Invalid webhook timestamp")]
    InvalidTimestamp,
    #[error("Webhook delivery timestamp outside replay window")]
    ReplayExpired,
    #[error("Webhook HMAC-SHA256 signature mismatch")]
    SignatureMismatch,
    #[error("Webhook signing key not configured")]
    KeyNotConfigured,
}

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("Connector not configured: {0}")]
    NotConfigured(String),
    #[error("Upstream gateway error ({status}): {detail}")]
    Gateway { status: u16, detail: String },
    #[error("Request failed: {0}")]
    Transport(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteFile {
    pub id: String,
    pub name: String,
    pub size: Option<u64>,
    pub sha1: Option<String>,
    pub modified_at: Option<String>,
}

#[async_trait]
pub trait StorageConnector: Send + Sync {
    fn provider(&self) -> &'static str;
    fn verify_webhook(&self, headers: &HeaderMap, body: &[u8]) -> Result<(), AuthError>;
    async fn list_folder(&self, folder_id: &str) -> Result<Vec<RemoteFile>, StorageError>;
    async fn download_file(&self, file_id: &str) -> Result<Bytes, StorageError>;
    async fn upload_artifact(
        &self,
        folder_id: &str,
        name: &str,
        data: &[u8],
    ) -> Result<RemoteFile, StorageError>;
}

#[derive(Clone, Default)]
pub struct ConnectorRegistry {
    connectors: HashMap<&'static str, Arc<dyn StorageConnector>>,
}

impl ConnectorRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, connector: Arc<dyn StorageConnector>) {
        self.connectors.insert(connector.provider(), connector);
    }

    pub fn get(&self, provider: &str) -> Option<Arc<dyn StorageConnector>> {
        self.connectors.get(provider).cloned()
    }
}
