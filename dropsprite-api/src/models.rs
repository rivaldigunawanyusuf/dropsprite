use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize};
use std::str::FromStr;

fn deserialize_decimal<'de, D>(deserializer: D) -> Result<Decimal, D::Error>
where
    D: Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    match val {
        serde_json::Value::String(s) => {
            Decimal::from_str(s.trim()).map_err(serde::de::Error::custom)
        }
        serde_json::Value::Number(n) => {
            Decimal::from_str(&n.to_string()).map_err(serde::de::Error::custom)
        }
        other => Err(serde::de::Error::custom(format!(
            "expected decimal string or number, got {other}"
        ))),
    }
}

fn deserialize_opt_decimal<'de, D>(deserializer: D) -> Result<Option<Decimal>, D::Error>
where
    D: Deserializer<'de>,
{
    let opt = Option::<serde_json::Value>::deserialize(deserializer)?;
    match opt {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::String(s)) => Decimal::from_str(s.trim())
            .map(Some)
            .map_err(serde::de::Error::custom),
        Some(serde_json::Value::Number(n)) => Decimal::from_str(&n.to_string())
            .map(Some)
            .map_err(serde::de::Error::custom),
        Some(other) => Err(serde::de::Error::custom(format!(
            "expected decimal string or number, got {other}"
        ))),
    }
}

pub fn decimal_to_cents(val: Decimal) -> i64 {
    let scaled = (val * Decimal::from(100)).round_dp(0);
    scaled.to_i64().unwrap_or(0)
}

pub fn f64_seed_to_cents(val: f64) -> i64 {
    // Used strictly when migrating legacy JSON seed numbers into exact integer cents.
    let s = format!("{val:.2}");
    Decimal::from_str(&s).map(decimal_to_cents).unwrap_or(0)
}

pub fn cents_to_f64_json(cents: i64) -> f64 {
    // Output-only conversion for compatibility with existing frontend display types.
    // All arithmetic and comparisons remain strictly in i64 cents / Decimal.
    let d = Decimal::new(cents, 2);
    d.to_f64().unwrap_or(0.0)
}

pub fn cents_to_decimal_string(cents: i64) -> String {
    format!("{:.2}", Decimal::new(cents, 2))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Persona {
    pub id: String,
    pub name: String,
    pub initials: String,
    pub role: String,
    pub company: String,
    pub email: String,
    pub workspace_name: String,
    pub plan: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderRule {
    pub id: String,
    pub label: String,
    pub description: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartFolder {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub path: String,
    pub active: bool,
    pub files_checked: i64,
    pub blocked_count: i64,
    pub last_activity: String,
    pub approval_threshold_usd: f64,
    pub summary: String,
    pub rules: Vec<FolderRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineItem {
    pub description: String,
    #[serde(deserialize_with = "deserialize_decimal")]
    pub qty: Decimal,
    #[serde(deserialize_with = "deserialize_decimal")]
    pub unit_price: Decimal,
    #[serde(deserialize_with = "deserialize_decimal")]
    pub amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckBadge {
    pub label: String,
    pub status: String,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceRegion {
    pub id: String,
    pub label: String,
    pub top_pct: f64,
    pub left_pct: f64,
    pub width_pct: f64,
    pub height_pct: f64,
    pub tone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TechnicalProof {
    pub sprite_id: String,
    pub execution_ms: i64,
    pub ai_cost_usd: f64,
    pub path_type: String,
    pub skill_name: String,
    pub skill_version: String,
    pub sha256: String,
    pub ast_check: String,
    pub network_policy: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked_attempt: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceRecord {
    pub id: String,
    pub invoice_number: String,
    pub file_name: String,
    pub file_size: String,
    pub file_type: String,
    #[serde(default)]
    pub starred: bool,
    pub owner_initials: String,
    pub folder_id: String,
    pub folder_name: String,
    pub vendor: String,
    pub vendor_email: String,
    pub received_at: String,
    pub due_date: String,
    pub subtotal: f64,
    pub tax: f64,
    pub total: f64,
    pub currency: String,
    pub iban_last4: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_iban_last4: Option<String>,
    pub status: String,
    pub headline_note: String,
    pub reason_detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspicious_excerpt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_duplicate_of: Option<String>,
    pub line_items: Vec<LineItem>,
    pub checks: Vec<CheckBadge>,
    pub regions: Vec<InvoiceRegion>,
    pub technical_proof: TechnicalProof,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationVersion {
    pub version: String,
    pub date: String,
    pub note: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationRule {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub folder_id: String,
    pub folder_name: String,
    pub active: bool,
    pub speed_label: String,
    pub ai_cost_label: String,
    pub files_processed: i64,
    pub last_run: String,
    pub current_version: String,
    pub plain_summary: String,
    pub checks_summary: Vec<String>,
    pub versions: Vec<AutomationVersion>,
    pub python_preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyPoint {
    pub label: String,
    pub documents: i64,
    pub hours_saved: f64,
    pub ai_cost_saved_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamMember {
    pub id: String,
    pub name: String,
    pub initials: String,
    pub email: String,
    pub role: String,
    pub two_factor: bool,
    pub last_active: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEntry {
    pub id: String,
    pub timestamp: String,
    pub actor: String,
    pub title: String,
    pub detail: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSnapshot {
    pub personas: Vec<Persona>,
    pub active_persona_id: String,
    pub is_authenticated: bool,
    pub developer_view: bool,
    pub folders: Vec<SmartFolder>,
    pub invoices: Vec<InvoiceRecord>,
    pub automations: Vec<AutomationRule>,
    pub weekly_stats: Vec<WeeklyPoint>,
    pub team_members: Vec<TeamMember>,
    pub activity_log: Vec<ActivityEntry>,
}

/// Strictly forbids unknown fields (including `status`) on pre-approval invoice edits.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PatchInvoiceRequest {
    pub vendor: Option<String>,
    pub vendor_email: Option<String>,
    pub invoice_number: Option<String>,
    pub due_date: Option<String>,
    pub iban_last4: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_decimal")]
    pub subtotal: Option<Decimal>,
    #[serde(default, deserialize_with = "deserialize_opt_decimal")]
    pub tax: Option<Decimal>,
    #[serde(default, deserialize_with = "deserialize_opt_decimal")]
    pub total: Option<Decimal>,
    pub line_items: Option<Vec<LineItem>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceStatusRequest {
    pub status: String,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfileRequest {
    pub name: Option<String>,
    pub role: Option<String>,
    pub company: Option<String>,
    pub email: Option<String>,
    pub workspace_name: Option<String>,
    pub developer_view: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTeamMemberRequest {
    pub name: String,
    pub email: String,
    pub role: String,
    #[serde(default = "default_true")]
    pub two_factor: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTeamMemberRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub role: Option<String>,
    pub two_factor: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateFolderRequest {
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub approval_threshold_usd: Option<Decimal>,
    pub summary: Option<String>,
    pub enabled_rule_ids: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFolderRequest {
    pub name: Option<String>,
    pub path: Option<String>,
    pub summary: Option<String>,
    pub active: Option<bool>,
    pub approval_threshold_usd: Option<Decimal>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFolderRulesRequest {
    pub active: Option<bool>,
    pub approval_threshold_usd: Option<Decimal>,
    pub rule_id: Option<String>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAutomationRequest {
    pub name: String,
    pub vendor: String,
    pub folder_id: String,
    pub plain_summary: Option<String>,
    pub checks_summary: Option<Vec<String>>,
    pub python_preview: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAutomationRequest {
    pub name: Option<String>,
    pub vendor: Option<String>,
    pub folder_id: Option<String>,
    pub active: Option<bool>,
    pub plain_summary: Option<String>,
    pub checks_summary: Option<Vec<String>>,
    pub note: Option<String>,
    pub python_preview: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RollbackAutomationRequest {
    pub version: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulateUploadRequest {
    pub preset: Option<String>,
    pub file_name: Option<String>,
    pub vendor: Option<String>,
    pub amount: Option<Decimal>,
    pub content: Option<String>,
}
