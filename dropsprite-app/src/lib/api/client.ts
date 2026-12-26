import type {
	ActivityEntry,
	AutomationRule,
	InvoiceRecord,
	SmartFolder,
	TeamMember,
	WorkspaceSnapshot
} from '$lib/types';

export interface HealthStatus {
	status: string;
	service: string;
	version: string;
	database: string;
	sandboxMode: boolean;
	spritesApiVersion: string;
	boxConnectorConfigured: boolean;
	openrouterConnectorConfigured: boolean;
}

export interface ServerEventPayload {
	eventType: string;
	entityId: string | null;
	message: string;
	timestamp: string;
}

export interface UploadResponse {
	id: string;
	status: 'needs_review' | 'approved' | 'blocked';
	scan: {
		originalFilename: string;
		sanitizedFilename: string;
		flags: string[];
		blocked: boolean;
		driftDetected: boolean;
		summary: string;
		suspiciousExcerpt?: string | null;
	};
}

const API_BASE = ((import.meta.env.VITE_API_BASE_URL as string | undefined) ?? '').replace(
	/\/$/,
	''
);

function apiUrl(path: string): string {
	return `${API_BASE}${path}`;
}

async function extractErrorMessage(res: Response): Promise<string> {
	try {
		const data = (await res.json()) as { error?: string };
		if (data?.error && typeof data.error === 'string') {
			return data.error;
		}
	} catch {
		// Fall through to generic status message.
	}
	return `Request failed (${res.status}).`;
}

async function requestJson<T>(path: string, init: RequestInit = {}): Promise<T> {
	const headers = new Headers(init.headers);
	if (init.body && !(init.body instanceof FormData) && !headers.has('Content-Type')) {
		headers.set('Content-Type', 'application/json');
	}
	const res = await fetch(apiUrl(path), {
		...init,
		headers,
		credentials: 'include'
	});
	if (!res.ok) {
		throw new Error(await extractErrorMessage(res));
	}
	return (await res.json()) as T;
}

export async function checkHealth(timeoutMs = 2500): Promise<HealthStatus | null> {
	try {
		const controller = new AbortController();
		const timer = setTimeout(() => controller.abort(), timeoutMs);
		try {
			const res = await fetch(apiUrl('/healthz'), {
				signal: controller.signal,
				credentials: 'include'
			});
			if (!res.ok) return null;
			return (await res.json()) as HealthStatus;
		} finally {
			clearTimeout(timer);
		}
	} catch {
		return null;
	}
}

export function fetchWorkspace(): Promise<WorkspaceSnapshot> {
	return requestJson<WorkspaceSnapshot>('/api/v1/workspace');
}

export function updateProfile(patch: {
	workspaceName?: string;
	name?: string;
	role?: string;
	company?: string;
	email?: string;
	developerView?: boolean;
}): Promise<{ ok: boolean; developerView: boolean }> {
	return requestJson('/api/v1/workspace/profile', {
		method: 'PATCH',
		body: JSON.stringify(patch)
	});
}

export function resetSandbox(): Promise<{ ok: boolean }> {
	return requestJson('/api/v1/sandbox/reset', { method: 'POST' });
}

export function createTeamMember(input: {
	name: string;
	email: string;
	role: TeamMember['role'];
	twoFactor: boolean;
}): Promise<TeamMember> {
	return requestJson<TeamMember>('/api/v1/team-members', {
		method: 'POST',
		body: JSON.stringify(input)
	});
}

export function updateTeamMember(
	id: string,
	patch: { name?: string; email?: string; role?: TeamMember['role']; twoFactor?: boolean }
): Promise<{ ok: boolean }> {
	return requestJson(`/api/v1/team-members/${encodeURIComponent(id)}`, {
		method: 'PATCH',
		body: JSON.stringify(patch)
	});
}

export function deleteTeamMember(id: string): Promise<{ ok: boolean }> {
	return requestJson(`/api/v1/team-members/${encodeURIComponent(id)}`, {
		method: 'DELETE'
	});
}

export function createFolder(input: {
	name: string;
	path: string;
	approvalThresholdUsd?: number;
	summary?: string;
	enabledRuleIds?: string[];
}): Promise<SmartFolder> {
	return requestJson<SmartFolder>('/api/v1/folders', {
		method: 'POST',
		body: JSON.stringify(input)
	});
}

export function updateFolder(
	id: string,
	patch: { name?: string; path?: string; summary?: string; active?: boolean; approvalThresholdUsd?: number }
): Promise<{ ok: boolean }> {
	return requestJson(`/api/v1/folders/${encodeURIComponent(id)}`, {
		method: 'PATCH',
		body: JSON.stringify(patch)
	});
}

export function updateFolderRules(
	id: string,
	patch: { active?: boolean; approvalThresholdUsd?: number; ruleId?: string; enabled?: boolean }
): Promise<{ ok: boolean }> {
	return requestJson(`/api/v1/folders/${encodeURIComponent(id)}/rules`, {
		method: 'PATCH',
		body: JSON.stringify(patch)
	});
}

export function deleteFolder(id: string): Promise<{ ok: boolean }> {
	return requestJson(`/api/v1/folders/${encodeURIComponent(id)}`, {
		method: 'DELETE'
	});
}

export function uploadFileToFolder(
	folderId: string,
	file: File,
	meta?: { vendor?: string; invoiceNumber?: string; ibanLast4?: string; total?: string }
): Promise<UploadResponse> {
	const form = new FormData();
	form.append('file', file, file.name);
	if (meta?.vendor) form.append('vendor', meta.vendor);
	if (meta?.invoiceNumber) form.append('invoiceNumber', meta.invoiceNumber);
	if (meta?.ibanLast4) form.append('ibanLast4', meta.ibanLast4);
	if (meta?.total) form.append('total', meta.total);
	return requestJson<UploadResponse>(`/api/v1/folders/${encodeURIComponent(folderId)}/upload`, {
		method: 'POST',
		body: form
	});
}

export function patchInvoice(
	id: string,
	patch: {
		invoiceNumber?: string;
		vendor?: string;
		vendorEmail?: string;
		dueDate?: string;
		ibanLast4?: string;
		subtotal?: string;
		tax?: string;
		total?: string;
	}
): Promise<{ ok: boolean }> {
	return requestJson(`/api/v1/invoices/${encodeURIComponent(id)}`, {
		method: 'PATCH',
		body: JSON.stringify(patch)
	});
}

export function approveInvoice(id: string): Promise<{ ok: boolean; status: string }> {
	return requestJson(`/api/v1/invoices/${encodeURIComponent(id)}/approve`, {
		method: 'POST'
	});
}

export function transitionInvoiceStatus(
	id: string,
	status: InvoiceRecord['status'],
	reason?: string
): Promise<{ ok: boolean; status: string }> {
	return requestJson(`/api/v1/invoices/${encodeURIComponent(id)}/status`, {
		method: 'POST',
		body: JSON.stringify({ status, reason })
	});
}

export function deleteBlocked(id: string): Promise<{ ok: boolean }> {
	return requestJson(`/api/v1/blocked/${encodeURIComponent(id)}`, {
		method: 'DELETE'
	});
}

export function createAutomation(input: {
	name: string;
	vendor: string;
	folderId: string;
	plainSummary?: string;
	checksSummary?: string[];
}): Promise<AutomationRule> {
	return requestJson<AutomationRule>('/api/v1/automations', {
		method: 'POST',
		body: JSON.stringify(input)
	});
}

export function updateAutomation(
	id: string,
	patch: {
		name?: string;
		vendor?: string;
		folderId?: string;
		active?: boolean;
		plainSummary?: string;
		checksSummary?: string[];
		note?: string;
	}
): Promise<{ ok: boolean; currentVersion: string }> {
	return requestJson(`/api/v1/automations/${encodeURIComponent(id)}`, {
		method: 'PATCH',
		body: JSON.stringify(patch)
	});
}

export function rollbackAutomation(
	id: string,
	version?: string
): Promise<{ ok: boolean; currentVersion: string }> {
	return requestJson(`/api/v1/automations/${encodeURIComponent(id)}/rollback`, {
		method: 'POST',
		body: JSON.stringify({ version })
	});
}

export function deleteAutomation(id: string): Promise<{ ok: boolean }> {
	return requestJson(`/api/v1/automations/${encodeURIComponent(id)}`, {
		method: 'DELETE'
	});
}

export function fetchActivity(): Promise<ActivityEntry[]> {
	return requestJson<ActivityEntry[]>('/api/v1/activity');
}

export function ledgerCsvUrl(): string {
	return apiUrl('/api/v1/exports/ledger.csv');
}

export function auditCsvUrl(): string {
	return apiUrl('/api/v1/exports/audit.csv');
}

const SSE_EVENTS = [
	'workspace_updated',
	'sandbox_reset',
	'team_updated',
	'folder_updated',
	'invoice_ingested',
	'invoice_updated',
	'invoice_approved',
	'invoice_status_changed',
	'blocked_deleted',
	'automation_updated',
	'webhook_received',
	'scanning_file',
	'waking_sprite',
	'running_skill',
	'compiling_skill',
	'blocked_injection',
	'completed',
	'sprite_sleeping'
];

export function connectEvents(onEvent: (ev: ServerEventPayload) => void): () => void {
	if (typeof window === 'undefined' || typeof EventSource === 'undefined') {
		return () => {};
	}
	let closed = false;
	let source: EventSource | null = null;
	let retryTimer: ReturnType<typeof setTimeout> | null = null;
	let backoffMs = 1500;

	const open = () => {
		if (closed) return;
		source = new EventSource(apiUrl('/api/v1/events'), { withCredentials: true });
		source.onopen = () => {
			backoffMs = 1500;
		};
		for (const name of SSE_EVENTS) {
			source.addEventListener(name, (e) => {
				try {
					const parsed = JSON.parse((e as MessageEvent).data) as ServerEventPayload;
					onEvent(parsed);
				} catch {
					// Ignore malformed keep-alive payload.
				}
			});
		}
		source.onerror = () => {
			source?.close();
			source = null;
			if (!closed) {
				retryTimer = setTimeout(open, backoffMs);
				backoffMs = Math.min(backoffMs * 2, 30000);
			}
		};
	};

	open();

	return () => {
		closed = true;
		if (retryTimer) clearTimeout(retryTimer);
		source?.close();
		source = null;
	};
}
