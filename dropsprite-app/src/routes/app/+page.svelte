<script lang="ts">
	import {
		ArrowRight,
		Download,
		FolderOpen,
		Plus
	} from '@lucide/svelte';
	import AppIcon from '$lib/components/AppIcon.svelte';
	import DropFileModal from '$lib/components/DropFileModal.svelte';
	import { goto } from '$app/navigation';
	import { formatUsd } from '$lib/format';
	import { workspace } from '$lib/stores/workspace.svelte';
	import type { InvoiceRecord } from '$lib/types';

	let chartMode = $state<'documents' | 'hours'>('documents');
	let hoveredIdx = $state<number | null>(null);
	let dropOpen = $state(false);

	const stats = $derived(workspace.data.weeklyStats);
	const maxVal = $derived(
		Math.max(
			1,
			...stats.map((p) => (chartMode === 'documents' ? p.documents : p.hoursSaved))
		)
	);
	const totalWeeklyDocs = $derived(stats.reduce((s, p) => s + p.documents, 0));
	const totalWeeklyHours = $derived(
		Math.round(stats.reduce((s, p) => s + p.hoursSaved, 0) * 10) / 10
	);

	function onDropResult(rec: InvoiceRecord) {
		if (rec.status === 'blocked') goto('/app/blocked');
		else if (rec.status === 'needs_review') goto('/app/review');
		else goto('/app/ledger');
	}
</script>

<div class="space-y-6">
	<!-- Greeting & quick actions -->
	<div class="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
		<div>
			<h1 class="font-display text-4xl leading-tight text-ink">
				Good morning, {workspace.activePersona.name.split(' ')[0]}
			</h1>
			<p class="mt-1 text-sm text-ink-secondary">
				Your Smart Folders checked {workspace.totalCheckedThisMonth} files this month and saved about
				<span class="font-medium text-ink">{workspace.hoursSavedThisMonth} hours</span> of manual review.
			</p>
		</div>

		<div class="flex flex-wrap gap-2.5">
			<button
				type="button"
				onclick={() => workspace.exportLedgerCsv()}
				class="ds-press inline-flex min-h-[40px] items-center gap-2 rounded-control border border-line-strong/40 bg-surface px-4 text-xs font-medium text-ink hover:bg-elevated"
			>
				<Download class="h-3.5 w-3.5" aria-hidden="true" />
				Export Ledger CSV
			</button>
			<button
				type="button"
				onclick={() => (dropOpen = true)}
				class="ds-press btn-primary inline-flex min-h-[40px] items-center gap-2 rounded-control px-4 text-xs font-semibold"
			>
				<Plus class="h-4 w-4" aria-hidden="true" />
				Try Dropping a File
			</button>
		</div>
	</div>

	<!-- 3 decision-grade operational KPI cards -->
	<div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
		<a
			href="/app/ledger"
			class="ds-card-lift group rounded-panel border border-line bg-surface p-5 shadow-xs hover:border-spruce/50"
		>
			<div class="flex items-center justify-between">
				<span class="text-xs font-medium text-ink-muted">Approved Total</span>
				<AppIcon name="verified" size={32} />
			</div>
			<p class="mt-3 font-mono text-2xl font-medium tabular-nums text-ink sm:text-[1.75rem]">
				{formatUsd(workspace.approvedTotalUsd)}
			</p>
			<p class="mt-2 flex items-center gap-1 text-xs font-medium text-spruce-ink">
				{workspace.approvedInvoices.length} invoices ready in ledger
				<ArrowRight class="ds-arrow-shift h-3 w-3" aria-hidden="true" />
			</p>
		</a>

		<a
			href="/app/review"
			class="ds-card-lift group rounded-panel border border-line bg-surface p-5 shadow-xs hover:border-amber-border"
		>
			<div class="flex items-center justify-between">
				<span class="text-xs font-medium text-ink-muted">Waiting for Your Review</span>
				<AppIcon name="clock" size={32} />
			</div>
			<p class="mt-3 font-mono text-2xl font-medium tabular-nums text-ink sm:text-[1.75rem]">
				{workspace.pendingReviewCount}
			</p>
			<p class="mt-2 flex items-center gap-1 text-xs font-medium text-amber-accent">
				{workspace.pendingReviewCount > 0 ? 'Open review queue' : 'All caught up'}
				<ArrowRight class="ds-arrow-shift h-3 w-3" aria-hidden="true" />
			</p>
		</a>

		<a
			href="/app/blocked"
			class="ds-card-lift group rounded-panel border border-line bg-surface p-5 shadow-xs hover:border-danger-border"
		>
			<div class="flex items-center justify-between">
				<span class="text-xs font-medium text-ink-muted">Blocked Safely</span>
				<AppIcon name="blocked" size={32} />
			</div>
			<p class="mt-3 font-mono text-2xl font-medium tabular-nums text-ink sm:text-[1.75rem]">
				{workspace.blockedCount}
			</p>
			<p class="mt-2 flex items-center gap-1 text-xs font-medium text-danger">
				{workspace.blockedCount > 0 ? 'Inspect suspicious files' : 'Zero active threats'}
				<ArrowRight class="ds-arrow-shift h-3 w-3" aria-hidden="true" />
			</p>
		</a>
	</div>

	<!-- 2:1 Primary Grid: Chart (2/3) + Needs Your Attention (1/3) -->
	<div class="grid grid-cols-1 gap-5 xl:grid-cols-[2fr_1fr]">
		<section class="rounded-panel border border-line bg-surface p-5 shadow-xs sm:p-6">
			<div class="flex flex-wrap items-start justify-between gap-3">
				<div>
					<h2 class="text-base font-semibold text-ink">Weekly Activity</h2>
					<p class="mt-0.5 text-xs text-ink-muted">
						{#if chartMode === 'documents'}
							{totalWeeklyDocs} files verified across {workspace.data.folders.filter((f) => f.active).length} active folders
						{:else}
							{totalWeeklyHours} hours saved from manual line-item checking
						{/if}
					</p>
				</div>
				<div class="inline-flex rounded-control border border-line bg-elevated p-0.5" role="tablist" aria-label="Chart metric">
					<button
						type="button"
						role="tab"
						aria-selected={chartMode === 'documents'}
						onclick={() => (chartMode = 'documents')}
						class="rounded-[7px] px-3 py-1 text-xs font-medium {chartMode === 'documents'
							? 'bg-surface text-ink shadow-xs'
							: 'text-ink-muted hover:text-ink'}"
					>
						Documents
					</button>
					<button
						type="button"
						role="tab"
						aria-selected={chartMode === 'hours'}
						onclick={() => (chartMode = 'hours')}
						class="rounded-[7px] px-3 py-1 text-xs font-medium {chartMode === 'hours'
							? 'bg-surface text-ink shadow-xs'
							: 'text-ink-muted hover:text-ink'}"
					>
						Hours Saved
					</button>
				</div>
			</div>

			<!-- Crisp responsive SVG bar chart -->
			<div class="mt-6 h-[240px] w-full sm:h-[260px]">
				<svg viewBox="0 0 640 230" class="h-full w-full" role="img" aria-label="Weekly document and time saved bar chart">
					{#each [0, 0.25, 0.5, 0.75, 1] as tick (tick)}
						{const y = $derived(190 - tick * 155)}
						<line x1="36" x2="624" y1={y} y2={y} stroke="var(--ds-border-subtle)" stroke-dasharray={tick === 0 ? undefined : '4 4'} />
						<text x="28" y={y + 4} text-anchor="end" font-size="10" fill="var(--ds-ink-muted)" font-family="JetBrains Mono, monospace">
							{chartMode === 'documents' ? Math.round(maxVal * tick) : (maxVal * tick).toFixed(1)}
						</text>
					{/each}

					{#each stats as pt, i (pt.label)}
						{const val = $derived(chartMode === 'documents' ? pt.documents : pt.hoursSaved)}
						{const barH = $derived(Math.max(6, (val / maxVal) * 155))}
						{const x = $derived(56 + i * 82)}
						{const y = $derived(190 - barH)}
						{const isHover = $derived(hoveredIdx === i)}
						<g
							role="graphics-symbol"
							aria-label={`${pt.label}: ${val} ${chartMode === 'documents' ? 'documents' : 'hours saved'}`}
							onmouseenter={() => (hoveredIdx = i)}
							onmouseleave={() => (hoveredIdx = null)}
							class="cursor-pointer"
						>
							<rect x={x - 10} y="20" width="66" height="175" fill="transparent" />
							<rect
								x={x}
								{y}
								width="46"
								height={barH}
								rx="8"
								fill={isHover || i === stats.length - 1 ? 'var(--ds-spruce)' : 'var(--ds-spruce-border)'}
								class="transition-all duration-200"
							/>
							<text
								x={x + 23}
								y={y - 7}
								text-anchor="middle"
								font-size="11"
								font-weight="500"
								fill="var(--ds-ink-primary)"
								font-family="JetBrains Mono, monospace"
								opacity={isHover || i === stats.length - 1 ? 1 : 0.72}
							>
								{chartMode === 'documents' ? val : `${val}h`}
							</text>
							<text
								x={x + 23}
								y="212"
								text-anchor="middle"
								font-size="11"
								fill="var(--ds-ink-muted)"
								font-family="Plus Jakarta Sans, sans-serif"
							>
								{pt.label}
							</text>
						</g>
					{/each}
				</svg>
			</div>
		</section>

		<!-- Needs Your Attention queue -->
		<section class="flex flex-col rounded-panel border border-line bg-surface p-5 shadow-xs sm:p-6">
			<h2 class="text-base font-semibold text-ink">Needs Your Attention</h2>
			<p class="mt-0.5 text-xs text-ink-muted">Simple decisions waiting for a quick click.</p>

			<div class="mt-4 flex-1 space-y-3">
				{#each workspace.blockedInvoices.slice(0, 1) as item (item.id)}
					<a
						href="/app/blocked"
						class="block rounded-card border border-danger-border bg-danger-soft/50 p-3.5 transition-colors hover:bg-danger-soft"
					>
						<div class="flex items-start gap-2.5">
							<AppIcon name="blocked" size={22} class="mt-0.5" />
							<div class="min-w-0">
								<p class="truncate text-sm font-semibold text-ink" title={item.fileName}>
									{item.fileName}
								</p>
								<p class="mt-0.5 text-xs leading-relaxed text-ink-secondary">{item.headlineNote}</p>
							</div>
						</div>
					</a>
				{/each}

				{#each workspace.pendingReviewInvoices.slice(0, 2) as item (item.id)}
					<a
						href="/app/review"
						class="block rounded-card border border-amber-border bg-amber-soft/50 p-3.5 transition-colors hover:bg-amber-soft"
					>
						<div class="flex items-start gap-2.5">
							<AppIcon name="alert" size={22} class="mt-0.5" />
							<div class="min-w-0">
								<p class="truncate text-sm font-semibold text-ink">
									{item.vendor} · <span class="font-mono tabular-nums">{formatUsd(item.total)}</span>
								</p>
								<p class="mt-0.5 text-xs leading-relaxed text-ink-secondary">{item.headlineNote}</p>
							</div>
						</div>
					</a>
				{/each}

				{#if workspace.pendingReviewCount === 0 && workspace.blockedCount === 0}
					<div class="flex flex-col items-center justify-center rounded-card border border-line bg-elevated/50 px-4 py-8 text-center">
						<AppIcon name="verified" size={36} />
						<p class="mt-2 text-sm font-semibold text-ink">Everything is up to date</p>
						<p class="mt-1 text-xs text-ink-muted">No pending reviews or blocked files right now.</p>
					</div>
				{/if}
			</div>

			<a
				href="/app/folders"
				class="mt-4 inline-flex items-center gap-1.5 text-xs font-medium text-spruce-ink hover:underline"
			>
				<FolderOpen class="h-3.5 w-3.5" aria-hidden="true" />
				Manage {workspace.data.folders.length} Smart Folders
			</a>
		</section>
	</div>

	<!-- Recent Activity strip -->
	<section class="rounded-panel border border-line bg-surface p-5 shadow-xs sm:p-6">
		<div class="flex items-center justify-between gap-2">
			<h2 class="text-base font-semibold text-ink">Recent Activity</h2>
			<a href="/app/activity" class="text-xs font-medium text-spruce-ink hover:underline">
				View full log
			</a>
		</div>
		<ul class="mt-4 divide-y divide-line">
			{#each workspace.data.activityLog.slice(0, 4) as entry (entry.id)}
				<li class="flex flex-col justify-between gap-1 py-3 sm:flex-row sm:items-center sm:gap-4">
					<div class="min-w-0">
						<p class="break-words text-sm font-medium text-ink [overflow-wrap:anywhere]">
							{entry.title}
						</p>
						<p class="mt-0.5 break-words text-xs text-ink-secondary [overflow-wrap:anywhere]">
							{entry.detail}
						</p>
					</div>
					<span class="shrink-0 font-mono text-[11px] text-ink-muted">{entry.timestamp}</span>
				</li>
			{/each}
		</ul>
	</section>
</div>

<DropFileModal bind:open={dropOpen} onResult={onDropResult} />
