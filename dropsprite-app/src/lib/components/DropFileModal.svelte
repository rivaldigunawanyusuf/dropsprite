<script lang="ts">
	import { Loader2, X } from '@lucide/svelte';
	import AppIcon, { type AppIconKey } from '$lib/components/AppIcon.svelte';
	import { workspace, type DropPreset } from '$lib/stores/workspace.svelte';
	import type { InvoiceRecord } from '$lib/types';

	let {
		open = $bindable(false),
		targetFolderId,
		targetFolderName,
		onResult
	}: {
		open: boolean;
		targetFolderId?: string;
		targetFolderName?: string;
		onResult?: (record: InvoiceRecord) => void;
	} = $props();

	let dialogEl = $state<HTMLDialogElement | null>(null);
	let dragOver = $state(false);
	let busyPreset = $state<DropPreset | null>(null);

	$effect(() => {
		const dlg = dialogEl;
		if (!dlg) return;
		if (open && !dlg.open) dlg.showModal();
		else if (!open && dlg.open) dlg.close();
	});

	async function runDrop(preset: DropPreset, fileName?: string, realFile?: File) {
		if (busyPreset) return;
		busyPreset = preset;
		const rec = await workspace.simulateIncomingFile(preset, fileName, targetFolderId, realFile);
		busyPreset = null;
		open = false;
		onResult?.(rec);
	}

	function onFilePick(e: Event) {
		const input = e.target as HTMLInputElement;
		const file = input.files?.[0];
		if (file) {
			void runDrop('custom', file.name, file);
		}
		input.value = '';
	}

	function onDrop(e: DragEvent) {
		e.preventDefault();
		dragOver = false;
		const file = e.dataTransfer?.files?.[0];
		if (file) {
			void runDrop('custom', file.name, file);
		}
	}

	const presets: {
		id: DropPreset;
		title: string;
		desc: string;
		icon: AppIconKey;
	}[] = [
		{
			id: 'clean',
			title: 'Clean vendor invoice',
			desc: 'Math matches to the cent and auto-files to your ledger in 0.27s ($0 AI cost).',
			icon: 'verified'
		},
		{
			id: 'duplicate',
			title: 'Duplicate invoice copy',
			desc: 'Same vendor, number, and total as INV-2026-0417. Pauses to avoid double payment.',
			icon: 'alert'
		},
		{
			id: 'iban_change',
			title: 'Bank account changed',
			desc: 'Vendor lists a new bank account ending in 6193 instead of 4022.',
			icon: 'alert'
		},
		{
			id: 'suspicious',
			title: 'Suspicious PDF (hidden text)',
			desc: 'Contains hidden instructions trying to bypass review. Stopped safely at the door.',
			icon: 'blocked'
		}
	];
</script>

<dialog
	bind:this={dialogEl}
	onclose={() => (open = false)}
	onclick={(e) => {
		if (e.target === dialogEl && !busyPreset) open = false;
	}}
	aria-labelledby="drop-file-title"
	class="w-[min(94vw,540px)]"
>
	<div class="rounded-panel border border-line bg-surface p-6 shadow-float">
		<div class="flex items-start justify-between gap-4">
			<div>
				<h2 id="drop-file-title" class="text-lg font-semibold text-ink">
					{targetFolderName ? `Upload into ${targetFolderName}` : 'Upload to your Smart Folder'}
				</h2>
				<p class="mt-1 text-sm text-ink-secondary">
					Upload any PDF or CSV, or pick a realistic sample below to watch DropSprite check it live.
				</p>
			</div>
			<button
				type="button"
				onclick={() => (open = false)}
				disabled={!!busyPreset}
				aria-label="Close drop dialog"
				class="rounded-chip p-1.5 text-ink-muted hover:bg-elevated hover:text-ink disabled:opacity-50"
			>
				<X class="h-4 w-4" aria-hidden="true" />
			</button>
		</div>

		{#if busyPreset}
			<div class="mt-6 flex flex-col items-center justify-center rounded-card border border-line bg-elevated px-6 py-12 text-center">
				<Loader2 class="h-8 w-8 animate-spin text-spruce-ink" aria-hidden="true" />
				<p class="mt-4 text-sm font-semibold text-ink">Checking math, duplicates &amp; safety...</p>
				<p class="mt-1 max-w-full break-words text-xs text-ink-muted [overflow-wrap:anywhere]">
					{workspace.processingFile ?? 'Inspecting document in isolated workspace'}
				</p>
			</div>
		{:else}
			<label
				ondragover={(e) => {
					e.preventDefault();
					dragOver = true;
				}}
				ondragleave={() => (dragOver = false)}
				ondrop={onDrop}
				class="mt-5 flex cursor-pointer flex-col items-center justify-center rounded-card border-2 border-dashed px-6 py-7 text-center transition-colors {dragOver
					? 'border-spruce bg-spruce-soft'
					: 'border-line-strong/40 bg-elevated/60 hover:border-spruce hover:bg-spruce-soft/40'}"
			>
				<input type="file" accept=".pdf,.csv,.xlsx" onchange={onFilePick} class="sr-only" />
				<AppIcon name="upload" size={44} />
				<span class="mt-3 text-sm font-medium text-ink">Click to choose a file or drag it here</span>
				<span class="mt-1 text-xs text-ink-muted">
					{workspace.backendMode === 'live'
						? 'PDF, CSV, or Excel (checked by live Rust scanner + Sprites 2.0)'
						: 'PDF, CSV, or Excel (processed safely in memory for this demo)'}
				</span>
			</label>

			<div class="mt-5">
				<p class="mb-2.5 text-xs font-medium text-ink-muted">Or try a 1-click sample scenario:</p>
				<div class="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
					{#each presets as item (item.id)}
						<button
							type="button"
							onclick={() => runDrop(item.id)}
							class="ds-press flex items-start gap-2.5 rounded-card border border-line bg-surface p-3.5 text-left hover:border-line-strong hover:bg-elevated/50"
						>
							<AppIcon name={item.icon} size={28} class="mt-0.5" />
							<span class="min-w-0">
								<span class="block text-sm font-medium text-ink">{item.title}</span>
								<span class="mt-0.5 block text-xs leading-relaxed text-ink-muted">{item.desc}</span>
							</span>
						</button>
					{/each}
				</div>
			</div>
		{/if}
	</div>
</dialog>
