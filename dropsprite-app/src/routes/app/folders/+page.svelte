<script lang="ts">
	import {
		AlertTriangle,
		CheckCircle2,
		ChevronDown,
		ChevronRight,
		Code2,
		Download,
		FolderPlus,
		Grid3x3,
		Info,
		List,
		Pause,
		Pencil,
		Play,
		RotateCcw,
		Search,
		ShieldAlert,
		ShieldCheck,
		Star,
		Trash2,
		Upload,
		X
	} from '@lucide/svelte';
	import AppIcon from '$lib/components/AppIcon.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import DropFileModal from '$lib/components/DropFileModal.svelte';
	import InvoiceEditorModal from '$lib/components/InvoiceEditorModal.svelte';
	import { formatUsd } from '$lib/format';
	import { workspace } from '$lib/stores/workspace.svelte';
	import type { InvoiceRecord, SmartFolder } from '$lib/types';

	// Familiar cloud-drive state
	let currentFolderId = $state<string | null>(null);
	let viewMode = $state<'list' | 'grid'>('list');
	let searchQuery = $state('');
	let statusFilter = $state<'all' | 'starred' | 'needs_review' | 'approved' | 'blocked'>('all');
	let sortBy = $state<'newest' | 'name' | 'amount'>('newest');
	let selectedIds = $state<string[]>([]);

	// Contextual Right-Hand Inspector (Box Content Sidebar / Drive info panel)
	let inspectorOpen = $state(true);
	let inspectorTab = $state<'smart' | 'details'>('smart');
	let selectedFileId = $state<string | null>(null);
	let selectedFolderCardId = $state<string | null>(null);
	let showTechProof = $state(false);
	let mobileInspectorEl = $state<HTMLDialogElement | null>(null);
	let mobileInspectorOpen = $state(false);

	// Modals & drag-drop
	let dropOpen = $state(false);
	let dragOverlay = $state(false);
	let newFolderOpen = $state(false);
	let newFolderDlg = $state<HTMLDialogElement | null>(null);
	let editingFolder = $state<SmartFolder | null>(null);
	let newFolderName = $state('');
	let newFolderPath = $state('/Finance/');
	let newFolderSummary = $state('');
	let newFolderThreshold = $state(5000);
	let keepBlockTarget = $state<InvoiceRecord | null>(null);
	let keepBlockOpen = $state(false);

	// File & Folder CRUD modal state
	let fileEditorOpen = $state(false);
	let editingFile = $state<InvoiceRecord | null>(null);
	let reopenFileTarget = $state<InvoiceRecord | null>(null);
	let reopenFileOpen = $state(false);
	let deleteFolderTarget = $state<SmartFolder | null>(null);
	let deleteFolderOpen = $state(false);

	const activeFolder = $derived<SmartFolder | null>(
		currentFolderId ? workspace.data.folders.find((f) => f.id === currentFolderId) ?? null : null
	);

	const inspectedFile = $derived<InvoiceRecord | null>(
		selectedFileId ? workspace.data.invoices.find((i) => i.id === selectedFileId) ?? null : null
	);

	const inspectedFolder = $derived<SmartFolder | null>(
		inspectedFile
			? null
			: activeFolder ??
				(selectedFolderCardId
					? workspace.data.folders.find((f) => f.id === selectedFolderCardId) ?? null
					: workspace.data.folders[0] ?? null)
	);

	const filteredFolders = $derived(
		currentFolderId
			? []
			: workspace.data.folders.filter((f) => {
					const q = searchQuery.trim().toLowerCase();
					if (!q) return true;
					return f.name.toLowerCase().includes(q) || f.path.toLowerCase().includes(q);
				})
	);

	const visibleFiles = $derived.by(() => {
		const q = searchQuery.trim().toLowerCase();
		const list = workspace.data.invoices.filter((inv) => {
			if (currentFolderId && inv.folderId !== currentFolderId) return false;
			if (statusFilter === 'starred' && !inv.starred) return false;
			if (statusFilter === 'needs_review' && inv.status !== 'needs_review') return false;
			if (statusFilter === 'approved' && inv.status !== 'approved') return false;
			if (statusFilter === 'blocked' && inv.status !== 'blocked') return false;
			if (!q) return true;
			return (
				inv.fileName.toLowerCase().includes(q) ||
				inv.vendor.toLowerCase().includes(q) ||
				inv.invoiceNumber.toLowerCase().includes(q)
			);
		});
		if (sortBy === 'name') {
			return [...list].sort((a, b) => a.fileName.localeCompare(b.fileName));
		}
		if (sortBy === 'amount') {
			return [...list].sort((a, b) => b.total - a.total);
		}
		return list;
	});

	const selectedReviewableCount = $derived(
		selectedIds.filter((id) =>
			workspace.data.invoices.some((i) => i.id === id && i.status === 'needs_review')
		).length
	);

	const allVisibleChecked = $derived(
		visibleFiles.length > 0 && visibleFiles.every((f) => selectedIds.includes(f.id))
	);

	function openFolder(folderId: string) {
		currentFolderId = folderId;
		selectedFileId = null;
		selectedFolderCardId = folderId;
		selectedIds = [];
		inspectorTab = 'smart';
	}

	function goRoot() {
		currentFolderId = null;
		selectedFileId = null;
		selectedIds = [];
	}

	function selectFolderCard(folderId: string) {
		selectedFileId = null;
		selectedFolderCardId = folderId;
		inspectorTab = 'smart';
		if (typeof window !== 'undefined' && window.innerWidth < 1280) {
			mobileInspectorOpen = true;
		}
	}

	function selectFile(inv: InvoiceRecord) {
		selectedFileId = inv.id;
		inspectorTab = 'smart';
		showTechProof = false;
		if (typeof window !== 'undefined' && window.innerWidth < 1280) {
			mobileInspectorOpen = true;
		}
	}

	function toggleSelect(id: string) {
		if (selectedIds.includes(id)) {
			selectedIds = selectedIds.filter((x) => x !== id);
		} else {
			selectedIds = [...selectedIds, id];
		}
	}

	function toggleSelectAll() {
		if (allVisibleChecked) {
			selectedIds = [];
		} else {
			selectedIds = visibleFiles.map((f) => f.id);
		}
	}

	function hasBankChange(inv: InvoiceRecord): boolean {
		return Boolean(inv.previousIbanLast4 && inv.previousIbanLast4 !== inv.ibanLast4);
	}

	function statusLabel(inv: InvoiceRecord): { label: string; cls: string } {
		if (inv.status === 'approved') {
			return { label: 'Verified', cls: 'bg-ok-soft text-ok' };
		}
		if (inv.status === 'blocked') {
			return { label: 'Blocked', cls: 'bg-danger-soft text-danger' };
		}
		if (hasBankChange(inv)) {
			return { label: 'Bank changed', cls: 'bg-amber-soft text-amber-accent' };
		}
		return { label: 'Needs review', cls: 'bg-amber-soft text-amber-accent' };
	}

	function onDropZone(e: DragEvent) {
		e.preventDefault();
		dragOverlay = false;
		const file = e.dataTransfer?.files?.[0];
		if (file) {
			void workspace.simulateIncomingFile('custom', file.name, currentFolderId ?? undefined).then((rec) => {
				selectedFileId = rec.id;
				inspectorOpen = true;
			});
		}
	}

	function openEditFolderModal(folder: SmartFolder) {
		editingFolder = folder;
		newFolderName = folder.name;
		newFolderPath = folder.path;
		newFolderSummary = folder.summary;
		newFolderThreshold = folder.approvalThresholdUsd;
		newFolderOpen = true;
	}

	function createFolder(e: SubmitEvent) {
		e.preventDefault();
		if (!newFolderName.trim()) return;
		if (editingFolder) {
			workspace.updateFolder(editingFolder.id, {
				name: newFolderName,
				path: newFolderPath,
				summary: newFolderSummary,
				approvalThresholdUsd: newFolderThreshold
			});
		} else {
			workspace.addFolder(newFolderName, newFolderPath, newFolderSummary);
		}
		editingFolder = null;
		newFolderName = '';
		newFolderPath = '/Finance/';
		newFolderSummary = '';
		newFolderThreshold = 5000;
		newFolderOpen = false;
	}

	$effect(() => {
		const dlg = newFolderDlg;
		if (!dlg) return;
		if (newFolderOpen && !dlg.open) dlg.showModal();
		else if (!newFolderOpen && dlg.open) {
			editingFolder = null;
			dlg.close();
		}
	});

	$effect(() => {
		const dlg = mobileInspectorEl;
		if (!dlg) return;
		if (mobileInspectorOpen && !dlg.open) dlg.showModal();
		else if (!mobileInspectorOpen && dlg.open) dlg.close();
	});
</script>

{#snippet inspectorBody(scope: 'desktop' | 'mobile')}
	{#if inspectedFile}
		{const st = $derived(statusLabel(inspectedFile))}
		<div class="flex h-full flex-col">
			<!-- Header -->
			<div class="flex items-start justify-between gap-2 border-b border-line px-4 py-3.5">
				<div class="flex min-w-0 items-center gap-2.5">
					<AppIcon name={inspectedFile.fileType === 'csv' ? 'csv-sheet' : 'pdf-doc'} size={28} />
					<div class="min-w-0">
						<p class="truncate text-sm font-semibold text-ink" title={inspectedFile.fileName}>
							{inspectedFile.fileName}
						</p>
						<p class="truncate text-[11px] text-ink-muted">{inspectedFile.vendor}</p>
					</div>
				</div>
				<button
					type="button"
					onclick={() => workspace.toggleStar(inspectedFile.id)}
					aria-label={inspectedFile.starred ? 'Remove star' : 'Add star'}
					class="shrink-0 rounded-chip p-1 text-ink-muted hover:bg-elevated"
				>
					<Star
						class="h-4 w-4 {inspectedFile.starred ? 'fill-amber-400 text-amber-500' : ''}"
						aria-hidden="true"
					/>
				</button>
			</div>

			<!-- Box-style contextual tabs -->
			<div class="grid grid-cols-2 border-b border-line text-xs font-semibold" role="tablist">
				<button
					type="button"
					role="tab"
					aria-selected={inspectorTab === 'smart'}
					onclick={() => (inspectorTab = 'smart')}
					class="border-b-2 py-2.5 transition-colors {inspectorTab === 'smart'
						? 'border-brand text-brand-ink'
						: 'border-transparent text-ink-muted hover:text-ink'}"
				>
					Smart Checks
				</button>
				<button
					type="button"
					role="tab"
					aria-selected={inspectorTab === 'details'}
					onclick={() => (inspectorTab = 'details')}
					class="border-b-2 py-2.5 transition-colors {inspectorTab === 'details'
						? 'border-brand text-brand-ink'
						: 'border-transparent text-ink-muted hover:text-ink'}"
				>
					Details
				</button>
			</div>

			<!-- Scrollable body -->
			<div class="flex-1 space-y-4 overflow-y-auto p-4">
				{#if inspectorTab === 'smart'}
					<!-- Compact visual document preview card -->
					<div class="rounded-card border border-line bg-canvas p-3.5">
						<div class="flex items-center justify-between gap-2">
							<span class="rounded-full px-2 py-0.5 text-[11px] font-medium {st.cls}">
								{st.label}
							</span>
							<span class="font-mono text-sm font-semibold tabular-nums text-ink">
								{formatUsd(inspectedFile.total)}
							</span>
						</div>
						<p class="mt-2.5 text-xs font-semibold text-ink">{inspectedFile.headlineNote}</p>
						<p class="mt-1 text-xs leading-relaxed text-ink-secondary">
							{inspectedFile.reasonDetail}
						</p>
					</div>

					{#if inspectedFile.suspiciousExcerpt}
						<div class="rounded-card border border-danger-border bg-danger-soft/55 p-3">
							<p class="text-[11px] font-semibold text-danger">Hidden content caught</p>
							<p class="mt-1 font-mono text-[11px] leading-relaxed text-ink">
								{inspectedFile.suspiciousExcerpt}
							</p>
						</div>
					{/if}

					<div>
						<p class="mb-2 text-[11px] font-semibold uppercase tracking-wide text-ink-muted">
							Automated checks
						</p>
						<ul class="space-y-2">
							{#each inspectedFile.checks as chk (chk.label)}
								<li class="flex items-start gap-2 rounded-control border border-line bg-surface p-2.5">
									{#if chk.status === 'pass'}
										<CheckCircle2 class="mt-0.5 h-3.5 w-3.5 shrink-0 text-ok" aria-hidden="true" />
									{:else if chk.status === 'warn'}
										<AlertTriangle class="mt-0.5 h-3.5 w-3.5 shrink-0 text-amber-accent" aria-hidden="true" />
									{:else}
										<ShieldAlert class="mt-0.5 h-3.5 w-3.5 shrink-0 text-danger" aria-hidden="true" />
									{/if}
									<div class="min-w-0">
										<p class="text-xs font-medium text-ink">{chk.label}</p>
										<p class="mt-0.5 text-[11px] text-ink-muted">{chk.detail}</p>
									</div>
								</li>
							{/each}
						</ul>
					</div>

					<!-- Progressive-disclosure technical proof -->
					<div class="border-t border-line pt-3">
						<button
							type="button"
							onclick={() => (showTechProof = !showTechProof)}
							class="inline-flex items-center gap-1.5 text-[11px] font-medium text-ink-muted hover:text-ink"
						>
							<Code2 class="h-3.5 w-3.5" aria-hidden="true" />
							Technical proof
							<ChevronDown
								class="h-3 w-3 transition-transform {showTechProof || workspace.data.developerView ? 'rotate-180' : ''}"
								aria-hidden="true"
							/>
						</button>
						{#if showTechProof || workspace.data.developerView}
							<dl class="mt-2 space-y-1.5 rounded-control bg-elevated/80 p-3 font-mono text-[11px]">
								<div class="flex justify-between gap-2">
									<dt class="text-ink-muted">Sprite</dt>
									<dd class="text-ink">{inspectedFile.technicalProof.spriteId}</dd>
								</div>
								<div class="flex justify-between gap-2">
									<dt class="text-ink-muted">Speed / AI</dt>
									<dd class="text-ok">{inspectedFile.technicalProof.executionMs}ms · $0.00</dd>
								</div>
								<div class="flex justify-between gap-2">
									<dt class="text-ink-muted">AST gate</dt>
									<dd class="text-ink">{inspectedFile.technicalProof.astCheck}</dd>
								</div>
							</dl>
						{/if}
					</div>
				{:else}
					<dl class="divide-y divide-line text-xs">
						<div class="flex justify-between gap-3 py-2.5">
							<dt class="text-ink-muted">Location</dt>
							<dd class="text-right font-medium text-ink">{inspectedFile.folderName}</dd>
						</div>
						<div class="flex justify-between gap-3 py-2.5">
							<dt class="text-ink-muted">Invoice #</dt>
							<dd class="font-mono text-ink">{inspectedFile.invoiceNumber}</dd>
						</div>
						<div class="flex justify-between gap-3 py-2.5">
							<dt class="text-ink-muted">Type / Size</dt>
							<dd class="uppercase text-ink">{inspectedFile.fileType} · {inspectedFile.fileSize}</dd>
						</div>
						<div class="flex justify-between gap-3 py-2.5">
							<dt class="text-ink-muted">Uploaded</dt>
							<dd class="text-ink">{inspectedFile.receivedAt}</dd>
						</div>
						<div class="flex justify-between gap-3 py-2.5">
							<dt class="text-ink-muted">Due date</dt>
							<dd class="text-ink">{inspectedFile.dueDate}</dd>
						</div>
						<div class="flex justify-between gap-3 py-2.5">
							<dt class="text-ink-muted">Bank account</dt>
							<dd class="font-mono text-ink">•••• {inspectedFile.ibanLast4}</dd>
						</div>
						<div class="py-2.5">
							<dt class="text-ink-muted">Sender email</dt>
							<dd class="mt-0.5 truncate text-ink">{inspectedFile.vendorEmail}</dd>
						</div>
					</dl>
				{/if}
			</div>

			<!-- Sticky action footer (domain-accurate controls per status) -->
			<div class="space-y-2 border-t border-line bg-canvas/60 p-3.5">
				{#if inspectedFile.status === 'needs_review'}
					<button
						type="button"
						onclick={() => workspace.approveInvoice(inspectedFile.id)}
						class="ds-press btn-primary flex min-h-[40px] w-full items-center justify-center gap-1.5 rounded-control text-xs font-semibold"
					>
						<CheckCircle2 class="h-3.5 w-3.5" aria-hidden="true" />
						Approve invoice
					</button>
					<a
						href="/app/review"
						class="flex min-h-[38px] w-full items-center justify-center rounded-control border border-line-strong/40 bg-surface text-xs font-medium text-ink hover:bg-elevated"
					>
						Open side-by-side review
					</a>
					<button
						type="button"
						onclick={() => {
							editingFile = inspectedFile;
							fileEditorOpen = true;
						}}
						class="flex min-h-[36px] w-full items-center justify-center gap-1.5 rounded-control border border-line bg-surface text-xs font-medium text-ink-secondary hover:bg-elevated hover:text-ink"
					>
						<Pencil class="h-3.5 w-3.5" aria-hidden="true" />
						Edit details
					</button>
				{:else if inspectedFile.status === 'blocked'}
					<button
						type="button"
						onclick={() => {
							keepBlockTarget = inspectedFile;
							keepBlockOpen = true;
						}}
						class="ds-press flex min-h-[40px] w-full items-center justify-center rounded-control bg-[#be123c] text-xs font-semibold text-white hover:bg-[#9f1239]"
					>
						Delete safely
					</button>
					<a
						href="/app/blocked"
						class="flex min-h-[38px] w-full items-center justify-center rounded-control border border-line-strong/40 bg-surface text-xs font-medium text-ink hover:bg-elevated"
					>
						View security details
					</a>
				{:else}
					<button
						type="button"
						onclick={() => workspace.exportSelectedCsv([inspectedFile.id], `${inspectedFile.invoiceNumber}.csv`)}
						class="ds-press flex min-h-[40px] w-full items-center justify-center gap-1.5 rounded-control border border-line-strong/40 bg-surface text-xs font-semibold text-ink hover:bg-elevated"
					>
						<Download class="h-3.5 w-3.5" aria-hidden="true" />
						Download summary CSV
					</button>
					<button
						type="button"
						onclick={() => {
							reopenFileTarget = inspectedFile;
							reopenFileOpen = true;
						}}
						class="flex min-h-[36px] w-full items-center justify-center gap-1.5 rounded-control border border-line bg-surface text-xs font-medium text-ink-secondary hover:bg-elevated hover:text-ink"
					>
						<RotateCcw class="h-3.5 w-3.5" aria-hidden="true" />
						Reopen to Review
					</button>
				{/if}
			</div>
		</div>
	{:else if inspectedFolder}
		<div class="flex h-full flex-col">
			<div class="flex items-start justify-between gap-2 border-b border-line px-4 py-3.5">
				<div class="flex min-w-0 items-center gap-2.5">
					<AppIcon name="folders" size={28} />
					<div class="min-w-0">
						<p class="truncate text-sm font-semibold text-ink">{inspectedFolder.name}</p>
						<p class="truncate font-mono text-[11px] text-ink-muted">{inspectedFolder.path}</p>
					</div>
				</div>
				<button
					type="button"
					onclick={() => workspace.toggleFolderStatus(inspectedFolder.id)}
					class="inline-flex shrink-0 items-center gap-1 rounded-full px-2.5 py-0.5 text-[11px] font-medium {inspectedFolder.active
						? 'bg-ok-soft text-ok'
						: 'bg-elevated text-ink-muted'}"
				>
					{#if inspectedFolder.active}
						<Pause class="h-2.5 w-2.5" aria-hidden="true" />
						On
					{:else}
						<Play class="h-2.5 w-2.5" aria-hidden="true" />
						Paused
					{/if}
				</button>
			</div>

			<div class="grid grid-cols-2 border-b border-line text-xs font-semibold" role="tablist">
				<button
					type="button"
					role="tab"
					aria-selected={inspectorTab === 'smart'}
					onclick={() => (inspectorTab = 'smart')}
					class="border-b-2 py-2.5 transition-colors {inspectorTab === 'smart'
						? 'border-brand text-brand-ink'
						: 'border-transparent text-ink-muted hover:text-ink'}"
				>
					Smart Rules
				</button>
				<button
					type="button"
					role="tab"
					aria-selected={inspectorTab === 'details'}
					onclick={() => (inspectorTab = 'details')}
					class="border-b-2 py-2.5 transition-colors {inspectorTab === 'details'
						? 'border-brand text-brand-ink'
						: 'border-transparent text-ink-muted hover:text-ink'}"
				>
					Details
				</button>
			</div>

			<div class="flex-1 space-y-3 overflow-y-auto p-4">
				{#if inspectorTab === 'smart'}
					<p class="text-xs leading-relaxed text-ink-secondary">
						Add-on checks that run automatically whenever a file lands inside this folder:
					</p>
					<div class="space-y-2">
						{#each inspectedFolder.rules as rule (rule.id)}
							<label class="flex cursor-pointer items-start justify-between gap-3 rounded-control border border-line bg-canvas p-3">
								<span>
									<span class="block text-xs font-semibold text-ink">{rule.label}</span>
									<span class="mt-0.5 block text-[11px] leading-snug text-ink-muted">{rule.description}</span>
								</span>
								<input
									type="checkbox"
									checked={rule.enabled}
									onchange={() => workspace.toggleFolderRule(inspectedFolder.id, rule.id)}
									class="mt-0.5 h-4 w-4 shrink-0 rounded accent-[#1d4ed8]"
								/>
							</label>
						{/each}
					</div>
					<div class="rounded-control bg-elevated/80 p-3">
						<label for="insp-thresh-{scope}" class="block text-xs font-medium text-ink">
							Ask for approval above (USD)
						</label>
						<input
							id="insp-thresh-{scope}"
							type="number"
							min="0"
							step="500"
							value={inspectedFolder.approvalThresholdUsd}
							onchange={(e) =>
								workspace.updateFolderThreshold(
									inspectedFolder.id,
									Number((e.target as HTMLInputElement).value)
								)}
							class="mt-2 w-full rounded-control border border-line-strong/40 bg-surface px-3 py-1.5 font-mono text-xs tabular-nums text-ink outline-none focus:border-brand"
						/>
					</div>
				{:else}
					<dl class="divide-y divide-line text-xs">
						<div class="flex justify-between gap-3 py-2.5">
							<dt class="text-ink-muted">Provider</dt>
							<dd class="font-medium text-ink">{inspectedFolder.provider} Cloud Storage</dd>
						</div>
						<div class="flex justify-between gap-3 py-2.5">
							<dt class="text-ink-muted">Files checked</dt>
							<dd class="font-mono text-ink">{inspectedFolder.filesChecked}</dd>
						</div>
						<div class="flex justify-between gap-3 py-2.5">
							<dt class="text-ink-muted">Blocked safely</dt>
							<dd class="font-mono text-danger">{inspectedFolder.blockedCount}</dd>
						</div>
						<div class="flex justify-between gap-3 py-2.5">
							<dt class="text-ink-muted">Last activity</dt>
							<dd class="text-ink">{inspectedFolder.lastActivity}</dd>
						</div>
					</dl>
					<p class="rounded-control bg-amber-soft/60 p-3 text-[11px] leading-relaxed text-amber-accent">
						Box currently issues full-folder read/write tokens. DropSprite blocks delete and link
						sharing actions automatically.
					</p>
				{/if}
			</div>

			<div class="space-y-2 border-t border-line bg-canvas/60 p-3.5">
				{#if currentFolderId !== inspectedFolder.id}
					<button
						type="button"
						onclick={() => openFolder(inspectedFolder.id)}
						class="ds-press btn-primary flex min-h-[40px] w-full items-center justify-center rounded-control text-xs font-semibold"
					>
						Open folder
					</button>
				{/if}
				<div class="grid grid-cols-2 gap-2">
					<button
						type="button"
						onclick={() => openEditFolderModal(inspectedFolder)}
						class="inline-flex min-h-[36px] items-center justify-center gap-1.5 rounded-control border border-line bg-surface text-xs font-medium text-ink-secondary hover:bg-elevated hover:text-ink"
					>
						<Pencil class="h-3.5 w-3.5" aria-hidden="true" />
						Edit folder
					</button>
					<button
						type="button"
						onclick={() => {
							deleteFolderTarget = inspectedFolder;
							deleteFolderOpen = true;
						}}
						class="inline-flex min-h-[36px] items-center justify-center gap-1.5 rounded-control border border-line bg-surface text-xs font-medium text-ink-secondary hover:border-danger-border hover:bg-danger-soft hover:text-danger"
					>
						<Trash2 class="h-3.5 w-3.5" aria-hidden="true" />
						Delete
					</button>
				</div>
			</div>
		</div>
	{/if}
{/snippet}

<!-- Main Drive Layout: Familiar Cloud Storage + Contextual Inspector -->
<div class="space-y-4">
	<!-- Top Drive Toolbar (Breadcrumbs + Primary actions) -->
	<div class="flex flex-col justify-between gap-3 lg:flex-row lg:items-center">
		<nav aria-label="Folder breadcrumbs" class="flex flex-wrap items-center gap-1.5 text-lg sm:text-2xl">
			<button
				type="button"
				onclick={goRoot}
				class="font-display font-semibold tracking-tight transition-colors {activeFolder
					? 'text-ink-muted hover:text-ink'
					: 'text-ink'}"
			>
				My Files
			</button>
			{#if activeFolder}
				<ChevronRight class="h-5 w-5 text-ink-muted" aria-hidden="true" />
				<span class="font-display font-semibold tracking-tight text-ink">
					{activeFolder.name}
				</span>
				<span
					class="ml-1.5 inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-[11px] font-medium {activeFolder.active
						? 'bg-brand-soft text-brand-ink'
						: 'bg-elevated text-ink-muted'}"
				>
					<ShieldCheck class="h-3 w-3" aria-hidden="true" />
					{activeFolder.active ? 'Smart checks on' : 'Paused'}
				</span>
			{/if}
		</nav>

		<div class="flex flex-wrap items-center gap-2">
			<button
				type="button"
				onclick={() => (newFolderOpen = true)}
				class="ds-press inline-flex min-h-[38px] items-center gap-1.5 rounded-control border border-line-strong/40 bg-surface px-3.5 text-xs font-semibold text-ink hover:bg-elevated"
			>
				<FolderPlus class="h-4 w-4 text-ink-secondary" aria-hidden="true" />
				New folder
			</button>
			<button
				type="button"
				onclick={() => (dropOpen = true)}
				class="ds-press btn-primary inline-flex min-h-[38px] items-center gap-1.5 rounded-control px-4 text-xs font-semibold shadow-cobalt"
			>
				<Upload class="h-4 w-4" aria-hidden="true" />
				Upload file
			</button>
		</div>
	</div>

	<!-- Secondary Search, Filter Pills, Sort, List/Grid & Inspector Toggle -->
	<div class="flex flex-col gap-3 rounded-card border border-line bg-surface p-3 shadow-xs lg:flex-row lg:items-center lg:justify-between">
		<div class="flex flex-1 flex-wrap items-center gap-2">
			<div class="relative min-w-[200px] flex-1 sm:max-w-xs">
				<Search class="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-ink-muted" aria-hidden="true" />
				<input
					type="search"
					bind:value={searchQuery}
					placeholder="Search files, vendors, or folders..."
					aria-label="Search files and folders"
					class="w-full rounded-control border border-line bg-canvas py-1.5 pl-9 pr-3 text-xs text-ink outline-none focus:border-brand focus:bg-surface sm:text-sm"
				/>
			</div>

			<div class="flex flex-wrap items-center gap-1" role="group" aria-label="Quick filters">
				{#each [
					{ id: 'all', label: 'All' },
					{ id: 'starred', label: 'Starred' },
					{ id: 'needs_review', label: 'Needs review' },
					{ id: 'approved', label: 'Verified' },
					{ id: 'blocked', label: 'Blocked' }
				] as f (f.id)}
					<button
						type="button"
						onclick={() => (statusFilter = f.id as typeof statusFilter)}
						class="rounded-full px-3 py-1 text-xs font-medium transition-colors {statusFilter === f.id
							? 'bg-brand-soft text-brand-ink'
							: 'text-ink-secondary hover:bg-elevated hover:text-ink'}"
					>
						{f.label}
					</button>
				{/each}
			</div>
		</div>

		<div class="flex items-center gap-2 self-end lg:self-auto">
			<select
				bind:value={sortBy}
				aria-label="Sort files"
				class="rounded-control border border-line bg-canvas px-2.5 py-1.5 text-xs font-medium text-ink outline-none focus:border-brand"
			>
				<option value="newest">Sort: Newest</option>
				<option value="name">Sort: Name</option>
				<option value="amount">Sort: Amount</option>
			</select>

			<div class="inline-flex rounded-control border border-line bg-elevated p-0.5" role="group" aria-label="View layout">
				<button
					type="button"
					onclick={() => (viewMode = 'list')}
					aria-label="List view"
					aria-pressed={viewMode === 'list'}
					class="rounded-[7px] p-1.5 {viewMode === 'list' ? 'bg-surface text-ink shadow-xs' : 'text-ink-muted hover:text-ink'}"
				>
					<List class="h-3.5 w-3.5" aria-hidden="true" />
				</button>
				<button
					type="button"
					onclick={() => (viewMode = 'grid')}
					aria-label="Grid view"
					aria-pressed={viewMode === 'grid'}
					class="rounded-[7px] p-1.5 {viewMode === 'grid' ? 'bg-surface text-ink shadow-xs' : 'text-ink-muted hover:text-ink'}"
				>
					<Grid3x3 class="h-3.5 w-3.5" aria-hidden="true" />
				</button>
			</div>

			<button
				type="button"
				onclick={() => {
					if (window.innerWidth < 1280) mobileInspectorOpen = true;
					else inspectorOpen = !inspectorOpen;
				}}
				aria-label="Toggle details panel"
				aria-pressed={inspectorOpen}
				title="Details & Smart Checks panel"
				class="inline-flex h-8 w-8 items-center justify-center rounded-control border transition-colors {inspectorOpen
					? 'border-brand-border bg-brand-soft text-brand-ink'
					: 'border-line bg-surface text-ink-secondary hover:bg-elevated'}"
			>
				<Info class="h-4 w-4" aria-hidden="true" />
			</button>
		</div>
	</div>

	<!-- Split Drive Surface: File Browser + Contextual Right-Hand Inspector -->
	<div class="grid grid-cols-1 items-start gap-4 {inspectorOpen ? 'xl:grid-cols-[1fr_336px]' : ''}">
		<!-- Central File & Folder Browser (with drag-drop overlay) -->
		<div
			role="region"
			aria-label="Cloud file browser"
			ondragover={(e) => {
				e.preventDefault();
				dragOverlay = true;
			}}
			ondragleave={() => (dragOverlay = false)}
			ondrop={onDropZone}
			class="relative min-h-[520px] min-w-0 space-y-5"
		>
			{#if dragOverlay}
				<div class="pointer-events-none fixed inset-0 z-50 flex items-center justify-center bg-[#070b14]/55 backdrop-blur-sm">
					<div class="rounded-panel border-2 border-dashed border-[#60a5fa] bg-surface px-10 py-8 text-center shadow-float">
						<AppIcon name="upload" size={48} class="mx-auto" />
						<p class="mt-3 text-base font-semibold text-ink">
							Drop to upload into {activeFolder?.name ?? 'Incoming Vendor Invoices'}
						</p>
						<p class="mt-1 text-xs text-ink-muted">DropSprite will check totals, duplicates &amp; safety automatically.</p>
					</div>
				</div>
			{/if}

			<!-- Smart Folder Add-On Banner when inside a folder -->
			{#if activeFolder}
				<div class="flex flex-wrap items-center justify-between gap-3 rounded-card border border-brand-border/70 bg-brand-soft/45 px-4 py-3">
					<div class="flex items-center gap-2.5 text-xs text-ink">
						<ShieldCheck class="h-4 w-4 shrink-0 text-brand-ink" aria-hidden="true" />
						<span>
							<strong>{activeFolder.rules.filter((r) => r.enabled).length} smart checks active</strong>
							· Ask approval above <span class="font-mono font-semibold">${activeFolder.approvalThresholdUsd.toLocaleString()}</span>
							· Synced with Box <span class="font-mono text-ink-secondary">{activeFolder.path}</span>
						</span>
					</div>
					<div class="flex items-center gap-2">
						<button
							type="button"
							onclick={() => {
								selectedFileId = null;
								inspectorTab = 'smart';
								if (window.innerWidth < 1280) mobileInspectorOpen = true;
								else inspectorOpen = true;
							}}
							class="text-xs font-semibold text-brand-ink hover:underline"
						>
							Edit rules
						</button>
						<button
							type="button"
							onclick={() => workspace.toggleFolderStatus(activeFolder.id)}
							class="rounded-control border border-line bg-surface px-2.5 py-1 text-xs font-medium text-ink hover:bg-elevated"
						>
							{activeFolder.active ? 'Pause' : 'Resume'}
						</button>
					</div>
				</div>
			{/if}

			<!-- Folders Section (at root) -->
			{#if filteredFolders.length > 0}
				<section>
					<h2 class="mb-2.5 text-xs font-semibold uppercase tracking-[0.06em] text-ink-muted">
						Folders
					</h2>
					<div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-2 2xl:grid-cols-4">
						{#each filteredFolders as folder (folder.id)}
							{const isPicked = $derived(!inspectedFile && inspectedFolder?.id === folder.id)}
							<div
								role="button"
								tabindex="0"
								onclick={() => selectFolderCard(folder.id)}
								ondblclick={() => openFolder(folder.id)}
								onkeydown={(e) => {
									if (e.key === 'Enter' || e.key === ' ') {
										e.preventDefault();
										openFolder(folder.id);
									}
								}}
								class="ds-card-lift group flex cursor-pointer items-center justify-between gap-3 rounded-card border p-3.5 shadow-xs {isPicked
									? 'border-brand bg-brand-soft/40'
									: 'border-line bg-surface hover:border-line-strong/60'}"
							>
								<div class="flex min-w-0 items-center gap-3">
									<span class="relative shrink-0">
										<AppIcon
											name="folders"
											size={34}
											class={folder.active ? '' : 'opacity-55 grayscale-[40%]'}
										/>
										{#if folder.active}
											<span
												title="Smart Checks active"
												class="absolute -bottom-0.5 -right-0.5 inline-flex h-3.5 w-3.5 items-center justify-center rounded-full border border-surface bg-ok text-white"
											>
												<ShieldCheck class="h-2.5 w-2.5" aria-hidden="true" />
											</span>
										{/if}
									</span>
									<div class="min-w-0">
										<p class="truncate text-sm font-semibold text-ink">{folder.name}</p>
										<p class="text-[11px] text-ink-muted">
											{folder.filesChecked} files · {folder.active ? `${folder.rules.filter((r) => r.enabled).length} checks` : 'Paused'}
										</p>
									</div>
								</div>
								<button
									type="button"
									onclick={(e) => {
										e.stopPropagation();
										openFolder(folder.id);
									}}
									aria-label={`Open ${folder.name}`}
									class="shrink-0 rounded-chip px-2 py-1 text-[11px] font-semibold text-brand-ink opacity-80 hover:bg-brand-soft group-hover:opacity-100"
								>
									Open
								</button>
							</div>
						{/each}
					</div>
				</section>
			{/if}

			<!-- Files Section (Familiar List or Grid View) -->
			<section>
				<div class="mb-2.5 flex items-center justify-between">
					<h2 class="text-xs font-semibold uppercase tracking-[0.06em] text-ink-muted">
						{activeFolder ? `Files in ${activeFolder.name}` : 'Recent files'} ({visibleFiles.length})
					</h2>
					{#if selectedIds.length === 0 && activeFolder}
						<span class="text-[11px] text-ink-muted">Drag any PDF or CSV onto this area to upload</span>
					{/if}
				</div>

				{#if visibleFiles.length === 0}
					<div class="flex flex-col items-center justify-center rounded-panel border border-dashed border-line-strong/40 bg-surface px-6 py-14 text-center">
						<AppIcon name="folders" size={44} />
						<p class="mt-3 text-sm font-semibold text-ink">No matching files here</p>
						<p class="mt-1 text-xs text-ink-muted">Upload a PDF or CSV, or clear your search filter.</p>
						<button
							type="button"
							onclick={() => (dropOpen = true)}
							class="btn-primary mt-4 rounded-control px-4 py-2 text-xs font-semibold"
						>
							Upload file
						</button>
					</div>
				{:else if viewMode === 'list'}
					<div class="overflow-hidden rounded-card border border-line bg-surface shadow-xs">
						<div class="overflow-x-auto">
							<table class="w-full min-w-[540px] text-left text-sm">
								<thead>
									<tr class="border-b border-line bg-elevated/55 text-[11px] font-semibold text-ink-muted">
										<th class="w-10 py-2.5 pl-4 pr-2">
											<input
												type="checkbox"
												checked={allVisibleChecked}
												onchange={toggleSelectAll}
												aria-label="Select all visible files"
												class="h-3.5 w-3.5 rounded accent-[#1d4ed8]"
											/>
										</th>
										<th class="py-2.5 pr-3">Name</th>
										<th class="py-2.5 px-3">Smart Check</th>
										<th class="py-2.5 px-3 text-right">Amount</th>
										<th class="hidden py-2.5 px-3 text-right 2xl:table-cell">Size</th>
										<th class="hidden py-2.5 pl-3 pr-4 text-right sm:table-cell">Modified</th>
									</tr>
								</thead>
								<tbody class="divide-y divide-line">
									{#each visibleFiles as inv (inv.id)}
										{const st = $derived(statusLabel(inv))}
										{const isSel = $derived(inspectedFile?.id === inv.id)}
										{const isChecked = $derived(selectedIds.includes(inv.id))}
										<tr
											onclick={() => selectFile(inv)}
											class="cursor-pointer transition-colors {isSel
												? 'bg-brand-soft/45'
												: 'hover:bg-elevated/45'}"
										>
											<td class="py-3 pl-4 pr-2" onclick={(e) => e.stopPropagation()}>
												<input
													type="checkbox"
													checked={isChecked}
													onchange={() => toggleSelect(inv.id)}
													aria-label={`Select ${inv.fileName}`}
													class="h-3.5 w-3.5 rounded accent-[#1d4ed8]"
												/>
											</td>
											<td class="py-3 pr-3">
												<div class="flex items-center gap-2.5">
													<button
														type="button"
														onclick={(e) => {
															e.stopPropagation();
															workspace.toggleStar(inv.id);
														}}
														aria-label={inv.starred ? `Unstar ${inv.fileName}` : `Star ${inv.fileName}`}
														class="shrink-0 text-ink-muted hover:text-amber-500"
													>
														<Star
															class="h-3.5 w-3.5 {inv.starred ? 'fill-amber-400 text-amber-500' : ''}"
															aria-hidden="true"
														/>
													</button>
													<AppIcon
														name={inv.fileType === 'csv' ? 'csv-sheet' : 'pdf-doc'}
														size={24}
													/>
													<div class="min-w-0 max-w-[200px] sm:max-w-[280px] lg:max-w-[320px]">
														<p class="truncate text-sm font-medium text-ink" title={inv.fileName}>
															{inv.fileName}
														</p>
														<p class="truncate text-[11px] text-ink-muted">
															{inv.vendor}{!activeFolder ? ` · ${inv.folderName}` : ''}
														</p>
													</div>
												</div>
											</td>
											<td class="py-3 px-3">
												<span class="inline-flex whitespace-nowrap rounded-full px-2.5 py-0.5 text-[11px] font-medium {st.cls}">
													{st.label}
												</span>
											</td>
											<td class="py-3 px-3 text-right font-mono text-xs font-medium tabular-nums text-ink">
												{formatUsd(inv.total)}
											</td>
											<td class="hidden whitespace-nowrap py-3 px-3 text-right text-xs text-ink-muted 2xl:table-cell">
												{inv.fileSize}
											</td>
											<td class="hidden whitespace-nowrap py-3 pl-3 pr-4 text-right text-xs text-ink-muted sm:table-cell">
												{inv.receivedAt}
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					</div>
				{:else}
					<!-- Familiar Grid View (thumbnail cards like Google Drive / Dropbox) -->
					<div class="grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-3">
						{#each visibleFiles as inv (inv.id)}
							{const st = $derived(statusLabel(inv))}
							{const isSel = $derived(inspectedFile?.id === inv.id)}
							{const isChecked = $derived(selectedIds.includes(inv.id))}
							<div
								role="button"
								tabindex="0"
								onclick={() => selectFile(inv)}
								onkeydown={(e) => {
									if (e.key === 'Enter' || e.key === ' ') {
										e.preventDefault();
										selectFile(inv);
									}
								}}
								class="ds-card-lift flex cursor-pointer flex-col overflow-hidden rounded-card border bg-surface shadow-xs {isSel
									? 'border-brand ring-1 ring-brand/40'
									: 'border-line hover:border-line-strong/60'}"
							>
								<!-- Document mini preview surface -->
								<div class="relative flex h-28 flex-col justify-between bg-canvas p-3.5">
									<div class="flex items-center justify-between">
										<input
											type="checkbox"
											checked={isChecked}
											onclick={(e) => e.stopPropagation()}
											onchange={() => toggleSelect(inv.id)}
											aria-label={`Select ${inv.fileName}`}
											class="h-3.5 w-3.5 rounded accent-[#1d4ed8]"
										/>
										<button
											type="button"
											onclick={(e) => {
												e.stopPropagation();
												workspace.toggleStar(inv.id);
											}}
											aria-label={inv.starred ? 'Unstar' : 'Star'}
											class="text-ink-muted hover:text-amber-500"
										>
											<Star
												class="h-3.5 w-3.5 {inv.starred ? 'fill-amber-400 text-amber-500' : ''}"
												aria-hidden="true"
											/>
										</button>
									</div>
									<div class="rounded-lg border border-line/80 bg-surface px-3 py-2 shadow-xs">
										<div class="flex items-center justify-between gap-2 text-[11px]">
											<span class="truncate font-mono text-ink-muted">{inv.invoiceNumber}</span>
											<span class="font-mono font-semibold tabular-nums text-ink">{formatUsd(inv.total)}</span>
										</div>
										<div class="mt-1.5 h-1.5 w-3/4 rounded-full bg-elevated"></div>
									</div>
								</div>

								<div class="flex flex-1 flex-col justify-between p-3.5">
									<div class="min-w-0">
										<p class="truncate text-sm font-medium text-ink" title={inv.fileName}>
											{inv.fileName}
										</p>
										<p class="mt-0.5 truncate text-[11px] text-ink-muted">{inv.vendor}</p>
									</div>
									<div class="mt-3 flex items-center justify-between gap-2">
										<span class="rounded-full px-2 py-0.5 text-[11px] font-medium {st.cls}">
											{st.label}
										</span>
										<span class="text-[11px] text-ink-muted">{inv.fileSize}</span>
									</div>
								</div>
							</div>
						{/each}
					</div>
				{/if}
			</section>
		</div>

		<!-- Desktop Docked Right-Hand Inspector Sidebar (Box Content Sidebar pattern) -->
		{#if inspectorOpen}
			<aside
				aria-label="File details and Smart Checks inspector"
				class="sticky top-20 hidden h-[calc(100vh-110px)] min-w-0 overflow-hidden rounded-panel border border-line bg-surface shadow-xs xl:block"
			>
				{@render inspectorBody('desktop')}
			</aside>
		{/if}
	</div>
</div>

<!-- Floating Multi-Select Action Bar (Google Drive / Dropbox pattern) -->
{#if selectedIds.length > 0}
	<div class="fixed bottom-5 left-1/2 z-40 flex -translate-x-1/2 flex-wrap items-center gap-2.5 rounded-full border border-line bg-[#0b1220] px-4 py-2 text-xs text-white shadow-float">
		<span class="font-semibold tabular-nums">{selectedIds.length} selected</span>
		<span class="h-4 w-px bg-white/20"></span>
		{#if selectedReviewableCount > 0}
			<button
				type="button"
				onclick={() => {
					workspace.bulkApprove(selectedIds);
					selectedIds = [];
				}}
				class="inline-flex items-center gap-1 rounded-full bg-[#2563eb] px-3 py-1 font-semibold text-white hover:bg-[#3b82f6]"
			>
				<CheckCircle2 class="h-3.5 w-3.5" aria-hidden="true" />
				Approve ({selectedReviewableCount})
			</button>
		{/if}
		<button
			type="button"
			onclick={() => workspace.exportSelectedCsv(selectedIds)}
			class="inline-flex items-center gap-1 rounded-full bg-white/10 px-3 py-1 font-medium hover:bg-white/20"
		>
			<Download class="h-3.5 w-3.5" aria-hidden="true" />
			Export CSV
		</button>
		<button
			type="button"
			onclick={() => (selectedIds = [])}
			aria-label="Clear selection"
			class="rounded-full p-1 text-white/75 hover:bg-white/15 hover:text-white"
		>
			<X class="h-3.5 w-3.5" aria-hidden="true" />
		</button>
	</div>
{/if}

<!-- Mobile/Tablet Inspector Sheet -->
<dialog
	bind:this={mobileInspectorEl}
	onclose={() => (mobileInspectorOpen = false)}
	onclick={(e) => {
		if (e.target === mobileInspectorEl) mobileInspectorOpen = false;
	}}
	class="w-[min(94vw,380px)]"
	aria-label="Details and Smart Checks"
>
	<div class="relative max-h-[85dvh] overflow-hidden rounded-panel border border-line bg-surface shadow-float">
		<button
			type="button"
			onclick={() => (mobileInspectorOpen = false)}
			aria-label="Close inspector"
			class="absolute right-2.5 top-2.5 z-10 rounded-chip bg-elevated p-1 text-ink-muted hover:text-ink"
		>
			<X class="h-4 w-4" aria-hidden="true" />
		</button>
		<div class="max-h-[85dvh] overflow-y-auto pt-2">
			{@render inspectorBody('mobile')}
		</div>
	</div>
</dialog>

<!-- Upload modal targeting the active open folder -->
<DropFileModal
	bind:open={dropOpen}
	targetFolderId={activeFolder?.id}
	targetFolderName={activeFolder?.name}
	onResult={(rec) => {
		selectedFileId = rec.id;
		inspectorTab = 'smart';
		if (window.innerWidth < 1280) mobileInspectorOpen = true;
		else inspectorOpen = true;
	}}
/>

<!-- New Smart Folder Dialog -->
<dialog
	bind:this={newFolderDlg}
	onclose={() => (newFolderOpen = false)}
	onclick={(e) => {
		if (e.target === newFolderDlg) newFolderOpen = false;
	}}
	aria-labelledby="add-folder-title"
	class="w-[min(94vw,460px)]"
>
	<div class="rounded-panel border border-line bg-surface p-6 shadow-float">
		<div class="flex items-start justify-between">
			<h2 id="add-folder-title" class="text-lg font-semibold text-ink">
				{editingFolder ? `Edit ${editingFolder.name}` : 'Create new folder'}
			</h2>
			<button
				type="button"
				onclick={() => (newFolderOpen = false)}
				aria-label="Close modal"
				class="rounded-chip p-1 text-ink-muted hover:bg-elevated hover:text-ink"
			>
				<X class="h-4 w-4" aria-hidden="true" />
			</button>
		</div>
		<form onsubmit={createFolder} class="mt-4 space-y-4">
			<div>
				<label for="new-f-name" class="mb-1 block text-sm font-medium text-ink">Folder name</label>
				<input
					id="new-f-name"
					type="text"
					required
					bind:value={newFolderName}
					placeholder="Utility & Office Bills"
					class="w-full rounded-control border border-line-strong/40 bg-surface px-3.5 py-2.5 text-sm text-ink outline-none focus:border-brand"
				/>
			</div>
			<div>
				<label for="new-f-path" class="mb-1 block text-sm font-medium text-ink">Box folder path</label>
				<input
					id="new-f-path"
					type="text"
					bind:value={newFolderPath}
					class="w-full rounded-control border border-line-strong/40 bg-surface px-3.5 py-2.5 font-mono text-xs text-ink outline-none focus:border-brand"
				/>
			</div>
			<div>
				<label for="new-f-desc" class="mb-1 block text-sm font-medium text-ink">What arrives here?</label>
				<textarea
					id="new-f-desc"
					rows="2"
					bind:value={newFolderSummary}
					placeholder="Monthly electric, water, and internet bills."
					class="w-full rounded-control border border-line-strong/40 bg-surface px-3.5 py-2.5 text-sm text-ink outline-none focus:border-brand"
				></textarea>
			</div>
			{#if editingFolder}
				<div>
					<label for="new-f-thresh" class="mb-1 block text-sm font-medium text-ink">
						Approval limit (USD)
					</label>
					<input
						id="new-f-thresh"
						type="number"
						min="0"
						step="500"
						bind:value={newFolderThreshold}
						class="w-full rounded-control border border-line-strong/40 bg-surface px-3.5 py-2 font-mono text-sm tabular-nums text-ink outline-none focus:border-brand"
					/>
				</div>
			{/if}
			<div class="flex justify-end gap-2.5 pt-2">
				<button
					type="button"
					onclick={() => (newFolderOpen = false)}
					class="min-h-[42px] rounded-control border border-line-strong/40 px-4 text-sm font-medium text-ink hover:bg-elevated"
				>
					Cancel
				</button>
				<button
					type="submit"
					class="btn-primary min-h-[42px] rounded-control px-4 text-sm font-semibold"
				>
					{editingFolder ? 'Save changes' : 'Create folder'}
				</button>
			</div>
		</form>
	</div>
</dialog>

<InvoiceEditorModal
	bind:open={fileEditorOpen}
	invoice={editingFile}
	onSaved={(id) => {
		selectedFileId = id;
	}}
/>

<ConfirmDialog
	bind:open={reopenFileOpen}
	title={`Reopen ${reopenFileTarget?.invoiceNumber ?? 'invoice'} to Review?`}
	description="This moves it out of Approved Ledger back to Review & Approve and records the change in the Activity Log."
	confirmLabel="Reopen to Review"
	tone="danger"
	onConfirm={() => {
		if (reopenFileTarget) workspace.reopenToReview(reopenFileTarget.id);
	}}
/>

<ConfirmDialog
	bind:open={deleteFolderOpen}
	title={`Delete folder "${deleteFolderTarget?.name ?? ''}"?`}
	description="Any files inside this folder will move safely into your primary remaining folder."
	confirmLabel="Delete folder"
	tone="danger"
	onConfirm={() => {
		if (deleteFolderTarget) {
			const fallbackId = workspace.deleteFolder(deleteFolderTarget.id);
			if (fallbackId && currentFolderId === deleteFolderTarget.id) {
				currentFolderId = fallbackId;
			}
			if (selectedFolderCardId === deleteFolderTarget.id) {
				selectedFolderCardId = fallbackId;
			}
		}
	}}
/>

<ConfirmDialog
	bind:open={keepBlockOpen}
	title={`Remove ${keepBlockTarget?.fileName ?? 'file'} permanently?`}
	description="This keeps the file blocked and removes it from your active list without touching your Approved Ledger."
	confirmLabel="Keep blocked & remove"
	tone="danger"
	onConfirm={() => {
		if (keepBlockTarget) {
			workspace.keepBlocked(keepBlockTarget.id);
			selectedFileId = null;
		}
	}}
/>
