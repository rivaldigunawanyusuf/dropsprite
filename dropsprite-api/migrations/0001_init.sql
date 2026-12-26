-- DropSprite SQLite WAL schema with immutable audit log triggers
-- All monetary columns are stored as exact integer cents (INTEGER), never IEEE-754 floats.

CREATE TABLE IF NOT EXISTS workspace_meta (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    personas_json TEXT NOT NULL,
    active_persona_id TEXT NOT NULL,
    is_authenticated INTEGER NOT NULL DEFAULT 1,
    developer_view INTEGER NOT NULL DEFAULT 0,
    weekly_stats_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS team_members (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    initials TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE,
    role TEXT NOT NULL CHECK (role IN ('Owner', 'Approver', 'Auditor (Read-Only)')),
    two_factor INTEGER NOT NULL DEFAULT 1,
    last_active TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS folders (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    provider TEXT NOT NULL DEFAULT 'Box',
    path TEXT NOT NULL,
    active INTEGER NOT NULL DEFAULT 1,
    files_checked INTEGER NOT NULL DEFAULT 0,
    blocked_count INTEGER NOT NULL DEFAULT 0,
    last_activity TEXT NOT NULL,
    approval_threshold_cents INTEGER NOT NULL DEFAULT 1000000,
    summary TEXT NOT NULL,
    rules_json TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS invoices (
    id TEXT PRIMARY KEY,
    invoice_number TEXT NOT NULL,
    file_name TEXT NOT NULL,
    file_size TEXT NOT NULL,
    file_type TEXT NOT NULL CHECK (file_type IN ('pdf', 'csv')),
    starred INTEGER NOT NULL DEFAULT 0,
    owner_initials TEXT NOT NULL,
    folder_id TEXT NOT NULL,
    folder_name TEXT NOT NULL,
    vendor TEXT NOT NULL,
    vendor_email TEXT NOT NULL,
    received_at TEXT NOT NULL,
    due_date TEXT NOT NULL,
    subtotal_cents INTEGER NOT NULL,
    tax_cents INTEGER NOT NULL,
    total_cents INTEGER NOT NULL,
    currency TEXT NOT NULL DEFAULT 'USD',
    iban_last4 TEXT NOT NULL,
    previous_iban_last4 TEXT,
    status TEXT NOT NULL CHECK (status IN ('needs_review', 'approved', 'blocked')),
    headline_note TEXT NOT NULL,
    reason_detail TEXT NOT NULL,
    suspicious_excerpt TEXT,
    is_duplicate_of TEXT,
    line_items_json TEXT NOT NULL,
    checks_json TEXT NOT NULL,
    regions_json TEXT NOT NULL,
    technical_proof_json TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_invoices_status ON invoices(status);
CREATE INDEX IF NOT EXISTS idx_invoices_vendor ON invoices(vendor);
CREATE INDEX IF NOT EXISTS idx_invoices_folder ON invoices(folder_id);
CREATE INDEX IF NOT EXISTS idx_invoices_dedup ON invoices(vendor, invoice_number, total_cents);

CREATE TABLE IF NOT EXISTS automations (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    vendor TEXT NOT NULL,
    folder_id TEXT NOT NULL,
    folder_name TEXT NOT NULL,
    active INTEGER NOT NULL DEFAULT 1,
    speed_label TEXT NOT NULL,
    ai_cost_label TEXT NOT NULL,
    files_processed INTEGER NOT NULL DEFAULT 0,
    last_run TEXT NOT NULL,
    current_version TEXT NOT NULL,
    plain_summary TEXT NOT NULL,
    checks_summary_json TEXT NOT NULL,
    versions_json TEXT NOT NULL,
    python_preview TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS activity_log (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    id TEXT NOT NULL UNIQUE,
    timestamp TEXT NOT NULL,
    actor TEXT NOT NULL,
    title TEXT NOT NULL,
    detail TEXT NOT NULL,
    category TEXT NOT NULL CHECK (category IN ('approved', 'blocked', 'review', 'folder', 'automation', 'export')),
    created_at TEXT NOT NULL
);

CREATE TRIGGER IF NOT EXISTS activity_log_no_update
BEFORE UPDATE ON activity_log
BEGIN
    SELECT RAISE(ABORT, 'activity_log is append-only');
END;

CREATE TRIGGER IF NOT EXISTS activity_log_no_delete
BEFORE DELETE ON activity_log
BEGIN
    SELECT RAISE(ABORT, 'activity_log is append-only');
END;

CREATE TABLE IF NOT EXISTS webhook_deliveries (
    delivery_id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    trigger_type TEXT NOT NULL,
    source_file_id TEXT,
    received_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sessions (
    token_hash TEXT PRIMARY KEY,
    persona_id TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('Owner', 'Approver', 'Auditor (Read-Only)')),
    actor_name TEXT NOT NULL,
    email TEXT NOT NULL,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL
);
