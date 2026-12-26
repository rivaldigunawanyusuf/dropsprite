<script lang="ts">
	import { CheckCircle2, Download, RotateCcw, Search } from '@lucide/svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import { formatUsd } from '$lib/format';
	import { workspace } from '$lib/stores/workspace.svelte';
	import type { InvoiceRecord } from '$lib/types';

	let query = $state('');
	let folderFilter = $state('all');
	let reopenTarget = $state<InvoiceRecord | null>(null);
	let reopenOpen = $state(false);

	const filtered = $derived(
		workspace.approvedInvoices.filter((inv) => {
			const matchesFolder = folderFilter === 'all' || inv.folderId === folderFilter;
			const q = query.trim().toLowerCase();
			const matchesQ =
				!q ||
				inv.vendor.toLowerCase().includes(q) ||
				inv.invoiceNumber.toLowerCase().includes(q) ||
				inv.fileName.toLowerCase().includes(q);
			return matchesFolder && matchesQ;
		})
	);

	const filteredTotal = $derived(filtered.reduce((s, i) => s + i.total, 0));
</script>

<div class="space-y-6">
	<div class="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
		<div>
			<h1 class="font-display text-4xl text-ink">Approved Ledger</h1>
			<p class="mt-1 text-sm text-ink-secondary">
				Read-only accounting record of verified invoices. To change an approved bill, reopen it back
				to Review so every change stays logged.
			</p>
		</div>
		<button
			type="button"
			onclick={() => workspace.exportLedgerCsv()}
			class="ds-press btn-primary inline-flex min-h-[42px] shrink-0 items-center gap-2 rounded-control px-4 text-sm font-semibold"
		>
			<Download class="h-4 w-4" aria-hidden="true" />
			Export CSV ({workspace.approvedInvoices.length})
		</button>
	</div>

	<div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
		<div class="relative w-full max-w-sm">
			<Search class="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-ink-muted" aria-hidden="true" />
			<input
				type="search"
				bind:value={query}
				placeholder="Search vendor or invoice number..."
				aria-label="Search approved invoices"
				class="w-full rounded-control border border-line-strong/40 bg-surface py-2 pl-9 pr-3 text-sm text-ink outline-none focus:border-spruce"
			/>
		</div>

		<select
			bind:value={folderFilter}
			aria-label="Filter by folder"
			class="rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-spruce"
		>
			<option value="all">All folders</option>
			{#each workspace.data.folders as f (f.id)}
				<option value={f.id}>{f.name}</option>
			{/each}
		</select>
	</div>

	<div class="overflow-hidden rounded-panel border border-line bg-surface shadow-xs">
		<div class="overflow-x-auto">
			<table class="w-full min-w-[740px] text-left text-sm">
				<thead>
					<tr class="border-b border-line bg-elevated/70 text-xs font-medium text-ink-muted">
						<th class="px-5 py-3">Invoice</th>
						<th class="px-4 py-3">Vendor</th>
						<th class="px-4 py-3">Folder</th>
						<th class="px-4 py-3">Due date</th>
						<th class="px-4 py-3">Bank</th>
						<th class="px-4 py-3 text-right">Total</th>
						<th class="px-4 py-3 text-right">Status</th>
						<th class="px-5 py-3 text-right">Action</th>
					</tr>
				</thead>
				<tbody class="divide-y divide-line">
					{#each filtered as inv (inv.id)}
						<tr class="transition-colors hover:bg-elevated/40">
							<td class="px-5 py-3.5 font-mono text-xs font-medium text-ink">
								{inv.invoiceNumber}
							</td>
							<td class="px-4 py-3.5">
								<span class="block font-medium text-ink">{inv.vendor}</span>
								<span
									class="block max-w-[240px] truncate text-xs text-ink-muted sm:max-w-[300px]"
									title={inv.fileName}
								>
									{inv.fileName}
								</span>
							</td>
							<td class="px-4 py-3.5 text-xs text-ink-secondary">{inv.folderName}</td>
							<td class="px-4 py-3.5 text-xs text-ink-secondary">{inv.dueDate}</td>
							<td class="px-4 py-3.5 font-mono text-xs text-ink-muted">•••• {inv.ibanLast4}</td>
							<td class="px-4 py-3.5 text-right font-mono text-sm font-medium tabular-nums text-ink">
								{formatUsd(inv.total)}
							</td>
							<td class="px-4 py-3.5 text-right">
								<span class="inline-flex items-center gap-1 rounded-full bg-spruce-soft px-2.5 py-0.5 text-xs font-medium text-spruce-ink">
									<CheckCircle2 class="h-3 w-3" aria-hidden="true" />
									Verified
								</span>
							</td>
							<td class="px-5 py-3.5 text-right">
								<button
									type="button"
									onclick={() => {
										reopenTarget = inv;
										reopenOpen = true;
									}}
									aria-label={`Reopen ${inv.invoiceNumber} to Review`}
									class="inline-flex min-h-[32px] items-center gap-1 rounded-control border border-line bg-surface px-2.5 text-xs font-medium text-ink-secondary hover:bg-elevated hover:text-ink"
								>
									<RotateCcw class="h-3 w-3" aria-hidden="true" />
									Reopen
								</button>
							</td>
						</tr>
					{/each}
				</tbody>
				<tfoot>
					<tr class="border-t border-line bg-elevated/50 text-sm font-semibold text-ink">
						<td colspan="5" class="px-5 py-3">Showing {filtered.length} approved invoices</td>
						<td class="px-4 py-3 text-right font-mono tabular-nums">{formatUsd(filteredTotal)}</td>
						<td colspan="2"></td>
					</tr>
				</tfoot>
			</table>
		</div>
	</div>
</div>

<ConfirmDialog
	bind:open={reopenOpen}
	title={`Reopen ${reopenTarget?.invoiceNumber ?? 'invoice'} to Review?`}
	description="This moves it out of Approved Ledger back to Review & Approve and records the change in the Activity Log."
	confirmLabel="Reopen to Review"
	tone="danger"
	onConfirm={() => {
		if (reopenTarget) workspace.reopenToReview(reopenTarget.id);
	}}
/>
