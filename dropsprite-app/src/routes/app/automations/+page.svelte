<script lang="ts">
	import { Check, ChevronDown, Code2, History, Pause, Pencil, Play, Plus, Trash2, X } from '@lucide/svelte';
	import AppIcon from '$lib/components/AppIcon.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import { workspace } from '$lib/stores/workspace.svelte';
	import type { AutomationRule } from '$lib/types';

	let openCodeId = $state<string>('');
	let rollbackTarget = $state<{ auto: AutomationRule; version: string } | null>(null);
	let rollbackOpen = $state(false);

	let editorOpen = $state(false);
	let editorDlg = $state<HTMLDialogElement | null>(null);
	let editingAuto = $state<AutomationRule | null>(null);
	let aName = $state('');
	let aVendor = $state('');
	let aFolderId = $state('');
	let aSummary = $state('');
	let aChecksText = $state('');

	let deleteTarget = $state<AutomationRule | null>(null);
	let deleteOpen = $state(false);

	function openCreate() {
		editingAuto = null;
		aName = '';
		aVendor = '';
		aFolderId = workspace.data.folders[0]?.id || '';
		aSummary = '';
		aChecksText = 'Matches invoice columns and line items\nVerifies exact tax total\nFlags bank account changes';
		editorOpen = true;
	}

	function openEdit(auto: AutomationRule) {
		editingAuto = auto;
		aName = auto.name;
		aVendor = auto.vendor;
		aFolderId = auto.folderId;
		aSummary = auto.plainSummary;
		aChecksText = auto.checksSummary.join('\n');
		editorOpen = true;
	}

	function submitAuto(e: SubmitEvent) {
		e.preventDefault();
		if (!aName.trim() || !aVendor.trim()) return;
		const checks = aChecksText
			.split('\n')
			.map((l) => l.trim())
			.filter(Boolean);
		if (editingAuto) {
			workspace.updateAutomation(editingAuto.id, {
				name: aName,
				vendor: aVendor,
				folderId: aFolderId,
				plainSummary: aSummary,
				checksSummary: checks
			});
		} else {
			workspace.createAutomation({
				name: aName,
				vendor: aVendor,
				folderId: aFolderId,
				plainSummary: aSummary,
				checksSummary: checks
			});
		}
		editorOpen = false;
	}

	$effect(() => {
		const dlg = editorDlg;
		if (!dlg) return;
		if (editorOpen && !dlg.open) dlg.showModal();
		else if (!editorOpen && dlg.open) dlg.close();
	});
</script>

<div class="space-y-6">
	<div class="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
		<div>
			<h1 class="font-display text-4xl text-ink">Saved Automations</h1>
			<p class="mt-1 text-sm text-ink-secondary">
				Once DropSprite learns a vendor layout, repeat invoices check in under a second for $0 in AI
				fees.
			</p>
		</div>
		<button
			type="button"
			onclick={openCreate}
			class="ds-press btn-primary inline-flex min-h-[42px] shrink-0 items-center gap-1.5 rounded-control px-4 text-sm font-semibold"
		>
			<Plus class="h-4 w-4" aria-hidden="true" />
			New automation
		</button>
	</div>

	<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
		{#each workspace.data.automations as auto (auto.id)}
			{const showCode = $derived(openCodeId === auto.id || workspace.data.developerView)}
			<article class="rounded-panel border border-line bg-surface p-5 shadow-xs sm:p-6">
				<div class="flex flex-wrap items-start justify-between gap-3">
					<div class="flex min-w-0 items-start gap-3">
						<AppIcon name="automations" size={36} />
						<div class="min-w-0">
							<h2 class="truncate text-base font-semibold text-ink">{auto.name}</h2>
							<p class="mt-0.5 text-xs text-ink-muted">
								{auto.vendor} · {auto.currentVersion} · {auto.filesProcessed} bills checked
							</p>
						</div>
					</div>
					<div class="flex shrink-0 items-center gap-1.5">
						<button
							type="button"
							onclick={() => workspace.toggleAutomation(auto.id)}
							class="ds-press inline-flex items-center gap-1.5 rounded-full border px-3 py-1 text-xs font-medium {auto.active
								? 'border-[var(--ds-spruce-border)] bg-spruce-soft text-spruce-ink'
								: 'border-line bg-elevated text-ink-muted'}"
						>
							{#if auto.active}
								<Pause class="h-3 w-3" aria-hidden="true" />
								On
							{:else}
								<Play class="h-3 w-3" aria-hidden="true" />
								Paused
							{/if}
						</button>
						<button
							type="button"
							onclick={() => openEdit(auto)}
							aria-label={`Edit ${auto.name}`}
							class="inline-flex h-8 w-8 items-center justify-center rounded-control border border-line bg-surface text-ink-secondary hover:bg-elevated hover:text-ink"
						>
							<Pencil class="h-3.5 w-3.5" aria-hidden="true" />
						</button>
						<button
							type="button"
							onclick={() => {
								deleteTarget = auto;
								deleteOpen = true;
							}}
							aria-label={`Delete ${auto.name}`}
							class="inline-flex h-8 w-8 items-center justify-center rounded-control border border-line bg-surface text-ink-secondary hover:border-danger-border hover:bg-danger-soft hover:text-danger"
						>
							<Trash2 class="h-3.5 w-3.5" aria-hidden="true" />
						</button>
					</div>
				</div>

				<p class="mt-3 text-sm leading-relaxed text-ink-secondary">{auto.plainSummary}</p>

				<div class="mt-4 flex flex-wrap gap-2 text-xs">
					<span class="rounded-chip bg-elevated px-2.5 py-1 font-mono text-ink">{auto.speedLabel}</span>
					<span class="rounded-chip bg-spruce-soft px-2.5 py-1 font-mono font-medium text-spruce-ink">
						{auto.aiCostLabel}
					</span>
					<span class="rounded-chip bg-elevated px-2.5 py-1 text-ink-muted">Last run: {auto.lastRun}</span>
				</div>

				<ul class="mt-4 space-y-1.5">
					{#each auto.checksSummary as line (line)}
						<li class="flex items-center gap-2 text-xs text-ink-secondary">
							<Check class="h-3.5 w-3.5 shrink-0 text-spruce-ink" aria-hidden="true" />
							{line}
						</li>
					{/each}
				</ul>

				{#if auto.versions.length > 1}
					<div class="mt-4 rounded-control border border-line bg-elevated/50 p-3">
						<p class="mb-2 flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wide text-ink-muted">
							<History class="h-3.5 w-3.5" aria-hidden="true" />
							Version history
						</p>
						<div class="space-y-1.5">
							{#each auto.versions as ver (ver.version)}
								<div class="flex items-center justify-between gap-2 text-xs">
									<span class="min-w-0 truncate text-ink-secondary">
										<strong class="font-mono text-ink">{ver.version}</strong> · {ver.note}
									</span>
									{#if auto.currentVersion !== ver.version}
										<button
											type="button"
											onclick={() => {
												rollbackTarget = { auto, version: ver.version };
												rollbackOpen = true;
											}}
											class="shrink-0 font-medium text-spruce-ink hover:underline"
										>
											Restore
										</button>
									{:else}
										<span class="shrink-0 text-[11px] font-medium text-spruce-ink">Current</span>
									{/if}
								</div>
							{/each}
						</div>
					</div>
				{/if}

				<div class="mt-4 border-t border-line pt-3">
					<button
						type="button"
						onclick={() => (openCodeId = openCodeId === auto.id ? '' : auto.id)}
						class="inline-flex items-center gap-2 text-xs font-medium text-ink-muted hover:text-ink"
					>
						<Code2 class="h-3.5 w-3.5" aria-hidden="true" />
						Inspect generated Python rule (optional)
						<ChevronDown
							class="h-3.5 w-3.5 transition-transform {showCode ? 'rotate-180' : ''}"
							aria-hidden="true"
						/>
					</button>
					{#if showCode}
						<pre class="mt-3 overflow-x-auto rounded-control border border-line bg-[#0b1220] p-4 font-mono text-[11px] leading-relaxed text-[#e8f0ff]"><code>{auto.pythonPreview}</code></pre>
					{/if}
				</div>
			</article>
		{/each}
	</div>
</div>

<!-- Create / Edit Automation Dialog -->
<dialog
	bind:this={editorDlg}
	onclose={() => (editorOpen = false)}
	onclick={(e) => {
		if (e.target === editorDlg) editorOpen = false;
	}}
	aria-labelledby="auto-dlg-title"
	class="w-[min(94vw,520px)]"
>
	<div class="rounded-panel border border-line bg-surface p-6 shadow-float">
		<div class="flex items-start justify-between gap-4">
			<div>
				<h2 id="auto-dlg-title" class="text-lg font-semibold text-ink">
					{editingAuto ? `Edit ${editingAuto.name}` : 'New automation rule'}
				</h2>
				<p class="mt-0.5 text-xs text-ink-muted">
					{editingAuto
						? 'Saving automatically creates a new version you can restore back from anytime.'
						: 'Describe how DropSprite should check repeat bills from this vendor.'}
				</p>
			</div>
			<button
				type="button"
				onclick={() => (editorOpen = false)}
				aria-label="Close automation dialog"
				class="shrink-0 rounded-chip p-1 text-ink-muted hover:bg-elevated hover:text-ink"
			>
				<X class="h-4 w-4" aria-hidden="true" />
			</button>
		</div>

		<form onsubmit={submitAuto} class="mt-5 space-y-4">
			<div class="grid grid-cols-1 gap-3.5 sm:grid-cols-2">
				<div>
					<label for="au-name" class="mb-1 block text-xs font-medium text-ink">Rule name</label>
					<input
						id="au-name"
						type="text"
						required
						bind:value={aName}
						placeholder="Pacific Supply Bills"
						class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-brand"
					/>
				</div>
				<div>
					<label for="au-vendor" class="mb-1 block text-xs font-medium text-ink">Vendor</label>
					<input
						id="au-vendor"
						type="text"
						required
						bind:value={aVendor}
						placeholder="Pacific Supply Co."
						class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-brand"
					/>
				</div>
			</div>
			<div>
				<label for="au-folder" class="mb-1 block text-xs font-medium text-ink">Smart Folder</label>
				<select
					id="au-folder"
					bind:value={aFolderId}
					class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-brand"
				>
					{#each workspace.data.folders as f (f.id)}
						<option value={f.id}>{f.name}</option>
					{/each}
				</select>
			</div>
			<div>
				<label for="au-summary" class="mb-1 block text-xs font-medium text-ink">Plain-English summary</label>
				<textarea
					id="au-summary"
					rows="2"
					bind:value={aSummary}
					placeholder="Checks line totals, tax, and confirms trusted bank details."
					class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-brand"
				></textarea>
			</div>
			<div>
				<label for="au-checks" class="mb-1 block text-xs font-medium text-ink">Checks (one per line)</label>
				<textarea
					id="au-checks"
					rows="3"
					bind:value={aChecksText}
					class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-xs text-ink outline-none focus:border-brand"
				></textarea>
			</div>
			<div class="flex justify-end gap-2.5 pt-2">
				<button
					type="button"
					onclick={() => (editorOpen = false)}
					class="min-h-[42px] rounded-control border border-line-strong/40 bg-surface px-4 text-sm font-medium text-ink hover:bg-elevated"
				>
					Cancel
				</button>
				<button
					type="submit"
					class="btn-primary min-h-[42px] rounded-control px-5 text-sm font-semibold"
				>
					{editingAuto ? 'Save new version' : 'Create automation'}
				</button>
			</div>
		</form>
	</div>
</dialog>

<ConfirmDialog
	bind:open={rollbackOpen}
	title={`Restore ${rollbackTarget?.auto.name ?? 'rule'} to ${rollbackTarget?.version ?? ''}?`}
	description="DropSprite will switch back to this previously verified rule version immediately. You can switch forward again anytime."
	confirmLabel="Restore version"
	tone="primary"
	onConfirm={() => {
		if (rollbackTarget) {
			workspace.rollbackAutomation(rollbackTarget.auto.id, rollbackTarget.version);
		}
	}}
/>

<ConfirmDialog
	bind:open={deleteOpen}
	title={`Delete automation "${deleteTarget?.name ?? ''}"?`}
	description="Future bills from this vendor will need a quick setup check before automating again."
	confirmLabel="Delete automation"
	tone="danger"
	onConfirm={() => {
		if (deleteTarget) workspace.deleteAutomation(deleteTarget.id);
	}}
/>
