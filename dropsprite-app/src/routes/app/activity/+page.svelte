<script lang="ts">
	import { Download, Lock } from '@lucide/svelte';
	import AppIcon, { type AppIconKey } from '$lib/components/AppIcon.svelte';
	import { workspace } from '$lib/stores/workspace.svelte';

	let catFilter = $state<'all' | 'approved' | 'blocked' | 'review'>('all');

	const filtered = $derived(
		catFilter === 'all'
			? workspace.data.activityLog
			: workspace.data.activityLog.filter((a) => a.category === catFilter)
	);

	function categoryIcon(cat: string): AppIconKey {
		if (cat === 'blocked') return 'blocked';
		if (cat === 'review') return 'alert';
		if (cat === 'folder') return 'folders';
		if (cat === 'automation') return 'automations';
		if (cat === 'export') return 'csv-sheet';
		return 'verified';
	}
</script>

<div class="space-y-6">
	<div class="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
		<div>
			<h1 class="font-display text-4xl text-ink">Activity Log</h1>
			<p class="mt-1 flex items-center gap-1.5 text-sm text-ink-secondary">
				<Lock class="h-3.5 w-3.5 shrink-0 text-ink-muted" aria-hidden="true" />
				<span>
					Tamper-evident, read-only record of every check, approval, export, and blocked file.
					Entries are logged automatically and cannot be edited or deleted.
				</span>
			</p>
		</div>
		<button
			type="button"
			disabled={workspace.data.activityLog.length === 0}
			onclick={() => workspace.exportActivityCsv()}
			class="ds-press inline-flex min-h-[40px] shrink-0 items-center gap-2 rounded-control border border-line-strong/40 bg-surface px-4 text-xs font-semibold text-ink hover:bg-elevated disabled:opacity-45"
		>
			<Download class="h-3.5 w-3.5" aria-hidden="true" />
			Export Audit CSV ({workspace.data.activityLog.length})
		</button>
	</div>

	<div class="flex flex-wrap gap-1.5" role="group" aria-label="Filter activity">
		{#each [['all', 'All'], ['approved', 'Approved'], ['review', 'Needs Review'], ['blocked', 'Blocked']] as [val, label] (val)}
			<button
				type="button"
				onclick={() => (catFilter = val as typeof catFilter)}
				class="rounded-full border px-3 py-1.5 text-xs font-medium {catFilter === val
					? 'border-spruce bg-spruce-soft text-spruce-ink'
					: 'border-line bg-surface text-ink-secondary hover:bg-elevated'}"
			>
				{label}
			</button>
		{/each}
	</div>

	<div class="rounded-panel border border-line bg-surface shadow-xs">
		{#if filtered.length === 0}
			<div class="px-6 py-14 text-center">
				<p class="text-sm font-semibold text-ink">No matching activity entries</p>
				<p class="mt-1 text-xs text-ink-muted">Try another filter category to view earlier events.</p>
			</div>
		{:else}
			<ul class="divide-y divide-line">
				{#each filtered as entry (entry.id)}
					<li class="flex items-start gap-3.5 px-5 py-4">
						<AppIcon name={categoryIcon(entry.category)} size={28} class="mt-0.5" />
						<div class="min-w-0 flex-1">
							<div class="flex flex-wrap items-baseline justify-between gap-2">
								<p class="break-words text-sm font-semibold text-ink [overflow-wrap:anywhere]">
									{entry.title}
								</p>
								<span class="shrink-0 font-mono text-[11px] text-ink-muted">{entry.timestamp}</span>
							</div>
							<p class="mt-0.5 break-words text-xs text-ink-secondary [overflow-wrap:anywhere]">
								{entry.detail}
							</p>
							<p class="mt-1 text-[11px] text-ink-muted">By {entry.actor}</p>
						</div>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
</div>
