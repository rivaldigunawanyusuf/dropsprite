export type ThemePreference = 'light' | 'dark' | 'system';

export type InvoiceStatus = 'needs_review' | 'approved' | 'blocked';

export interface Persona {
	id: string;
	name: string;
	initials: string;
	role: string;
	company: string;
	email: string;
	workspaceName: string;
	plan: string;
}

export interface FolderRule {
	id: string;
	label: string;
	description: string;
	enabled: boolean;
}

export interface SmartFolder {
	id: string;
	name: string;
	provider: 'Box';
	path: string;
	active: boolean;
	filesChecked: number;
	blockedCount: number;
	lastActivity: string;
	approvalThresholdUsd: number;
	summary: string;
	rules: FolderRule[];
}

export interface LineItem {
	description: string;
	qty: number;
	unitPrice: number;
	amount: number;
}

export interface CheckBadge {
	label: string;
	status: 'pass' | 'warn' | 'fail';
	detail: string;
	regionId?: string;
}

export interface InvoiceRegion {
	id: string;
	label: string;
	topPct: number;
	leftPct: number;
	widthPct: number;
	heightPct: number;
	tone: 'ok' | 'warn' | 'danger';
}

export interface TechnicalProof {
	spriteId: string;
	executionMs: number;
	aiCostUsd: number;
	pathType: 'saved_rule' | 'first_time_setup' | 'blocked_in_sandbox';
	skillName: string;
	skillVersion: string;
	sha256: string;
	astCheck: 'PASS' | 'FLAGGED';
	networkPolicy: string;
	blockedAttempt?: string;
}

export interface InvoiceRecord {
	id: string;
	invoiceNumber: string;
	fileName: string;
	fileSize: string;
	fileType: 'pdf' | 'csv';
	starred?: boolean;
	ownerInitials: string;
	folderId: string;
	folderName: string;
	vendor: string;
	vendorEmail: string;
	receivedAt: string;
	dueDate: string;
	subtotal: number;
	tax: number;
	total: number;
	currency: string;
	ibanLast4: string;
	previousIbanLast4?: string;
	status: InvoiceStatus;
	headlineNote: string;
	reasonDetail: string;
	suspiciousExcerpt?: string;
	isDuplicateOf?: string;
	lineItems: LineItem[];
	checks: CheckBadge[];
	regions: InvoiceRegion[];
	technicalProof: TechnicalProof;
}

export interface AutomationVersion {
	version: string;
	date: string;
	note: string;
	sha256: string;
}

export interface AutomationRule {
	id: string;
	name: string;
	vendor: string;
	folderId: string;
	folderName: string;
	active: boolean;
	speedLabel: string;
	aiCostLabel: string;
	filesProcessed: number;
	lastRun: string;
	currentVersion: string;
	plainSummary: string;
	checksSummary: string[];
	versions: AutomationVersion[];
	pythonPreview: string;
}

export interface WeeklyPoint {
	label: string;
	documents: number;
	hoursSaved: number;
	aiCostSavedUsd: number;
}

export interface TeamMember {
	id: string;
	name: string;
	initials: string;
	email: string;
	role: 'Owner' | 'Approver' | 'Auditor (Read-Only)';
	twoFactor: boolean;
	lastActive: string;
}

export interface ActivityEntry {
	id: string;
	timestamp: string;
	actor: string;
	title: string;
	detail: string;
	category: 'approved' | 'blocked' | 'review' | 'folder' | 'automation' | 'export';
}

export interface WorkspaceSnapshot {
	personas: Persona[];
	activePersonaId: string;
	isAuthenticated: boolean;
	developerView: boolean;
	folders: SmartFolder[];
	invoices: InvoiceRecord[];
	automations: AutomationRule[];
	weeklyStats: WeeklyPoint[];
	teamMembers: TeamMember[];
	activityLog: ActivityEntry[];
}
