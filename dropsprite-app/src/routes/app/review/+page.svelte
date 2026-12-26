<script lang="ts">
	import {
		AlertTriangle,
		CheckCircle2,
		ChevronDown,
		Code2,
		Pencil,
		ShieldAlert
	} from '@lucide/svelte';
	import AppIcon from '$lib/components/AppIcon.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import InvoiceEditorModal from '$lib/components/InvoiceEditorModal.svelte';
	import { formatUsd } from '$lib/format';
	import { workspace } from '$lib/stores/workspace.svelte';

	let filter = $state<'pending' | 'all'>('pending');
	let selectedId = $state<string>('');
	let activeRegion = $state<string | null>(null);
	let showTech = $state(false);
	let approveConfirmOpen = $state(false);
	let blockConfirmOpen = $state(false);
	let editOpen = $state(false);

	const visibleList = $derived(
		filter === 'pending'
			? workspace.pendingReviewInvoices
			: workspace.data.invoices.filter((i) => i.status !== 'blocked')
	);

	const selected = $derived(
		visibleList.find((i) => i.id === selectedId) ?? visibleList[0] ?? null
	);

	const hasBankChange = $derived(
		Boolean(
			selected &&
				selected.previousIbanLast4 &&
				selected.previousIbanLast4 !== selected.ibanLast4
		)
	);

	function requestApprove() {
		if (!selected) return;
		if (hasBankChange || selected.total > 10000 || selected.isDuplicateOf) {
			approveConfirmOpen = true;
		} else {
			workspace.approveInvoice(selected.id);
		}
	}
</script>

<div class="space-y-6">
	<div class="flex flex-col justify-between gap-3 sm:flex-row sm:items-end">
		<div>
			<h1 class="font-display text-4xl text-ink">Review &amp; Approve</h1>
			<p class="mt-1 text-sm text-ink-secondary">
				Double-check flagged invoices side by side before adding them to your ledger.
			</p>
		</div>

		<div class="inline-flex rounded-control border border-line bg-elevated p-0.5" role="tablist">
			<button
				type="button"
				role="tab"
				aria-selected={filter === 'pending'}
				onclick={() => (filter = 'pending')}
				class="rounded-[7px] px-3.5 py-1.5 text-xs font-medium {filter === 'pending'
					? 'bg-surface text-ink shadow-xs'
					: 'text-ink-muted hover:text-ink'}"
			>
				Waiting ({workspace.pendingReviewCount})
			</button>
			<button
				type="button"
				role="tab"
				aria-selected={filter === 'all'}
				onclick={() => (filter = 'all')}
				class="rounded-[7px] px-3.5 py-1.5 text-xs font-medium {filter === 'all'
					? 'bg-surface text-ink shadow-xs'
					: 'text-ink-muted hover:text-ink'}"
			>
				All Invoices
			</button>
		</div>
	</div>

	{#if visibleList.length === 0}
		<div class="flex flex-col items-center justify-center rounded-panel border border-line bg-surface px-6 py-16 text-center">
			<AppIcon name="verified" size={44} />
			<h2 class="mt-3 text-lg font-semibold text-ink">All invoices reviewed</h2>
			<p class="mt-1 max-w-sm text-sm text-ink-secondary">
				Nothing is waiting for your approval right now. Click "Drop a File" above anytime to test a
				new invoice.
			</p>
			<button
				type="button"
				onclick={() => (filter = 'all')}
				class="mt-5 rounded-control border border-line-strong/50 bg-surface px-4 py-2 text-xs font-medium text-ink hover:bg-elevated"
			>
				View approved invoices
			</button>
		</div>
	{:else}
		<div class="grid grid-cols-1 gap-5 xl:grid-cols-[320px_1fr]">
			<!-- Left queue -->
			<div class="space-y-2.5" role="list" aria-label="Invoice review queue">
				{#each visibleList as inv (inv.id)}
					{const isSelected = $derived(selected?.id === inv.id)}
					<button
						type="button"
						onclick={() => {
							selectedId = inv.id;
							activeRegion = null;
						}}
						class="w-full rounded-card border p-4 text-left transition-colors {isSelected
							? 'border-spruce bg-surface shadow-card'
							: 'border-line bg-surface hover:border-line-strong hover:bg-elevated/40'}"
					>
						<div class="flex items-center justify-between gap-2">
							<span class="truncate text-sm font-semibold text-ink">{inv.vendor}</span>
							<span class="shrink-0 font-mono text-xs font-medium tabular-nums text-ink">
								{formatUsd(inv.total)}
							</span>
						</div>
						<p class="mt-1 font-mono text-[11px] text-ink-muted">{inv.invoiceNumber}</p>
						<div class="mt-2.5 flex items-center justify-between gap-2">
							<span
								class="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-medium {inv.status ===
								'approved'
									? 'bg-spruce-soft text-spruce-ink'
									: 'bg-amber-soft text-amber-accent'}"
							>
								{#if inv.status === 'approved'}
									<CheckCircle2 class="h-3 w-3" aria-hidden="true" />
									Approved
								{:else}
									<AlertTriangle class="h-3 w-3" aria-hidden="true" />
									Needs review
								{/if}
							</span>
							<span class="text-[11px] text-ink-muted">{inv.receivedAt}</span>
						</div>
					</button>
				{/each}
			</div>

			<!-- Right side-by-side preview + checks -->
			{#if selected}
				<div class="rounded-panel border border-line bg-surface p-5 shadow-xs sm:p-6">
					<div class="flex flex-wrap items-start justify-between gap-4 border-b border-line pb-4">
						<div class="min-w-0 flex-1">
							<h2 class="text-lg font-semibold text-ink">{selected.vendor}</h2>
							<p class="mt-0.5 break-words text-xs text-ink-muted [overflow-wrap:anywhere]">
								{selected.fileName} · Received {selected.receivedAt} · Due {selected.dueDate}
							</p>
						</div>
						<div class="flex shrink-0 items-center gap-2.5">
							<span class="font-mono text-2xl font-medium tabular-nums text-ink">
								{formatUsd(selected.total)}
							</span>
							{#if selected.status === 'needs_review'}
								<button
									type="button"
									onclick={() => (editOpen = true)}
									aria-label={`Edit ${selected.invoiceNumber}`}
									class="inline-flex h-8 w-8 items-center justify-center rounded-control border border-line bg-surface text-ink-secondary hover:bg-elevated hover:text-ink"
								>
									<Pencil class="h-3.5 w-3.5" aria-hidden="true" />
								</button>
							{/if}
						</div>
					</div>

					<div class="mt-5 grid grid-cols-1 gap-6 lg:grid-cols-2">
						<!-- Realistic paper invoice sheet preview -->
						<div class="relative rounded-card border border-line bg-[#fbfcfe] p-5 text-[#0b1220] shadow-xs">
							<div
								class="rounded-control p-2.5 transition-colors {activeRegion === 'header'
									? 'bg-[#fef3c7]/80 ring-2 ring-[#b45309]'
									: 'bg-transparent'}"
							>
								<div class="flex items-start justify-between gap-3">
									<div>
										<p class="text-sm font-bold">{selected.vendor}</p>
										<p class="text-[11px] text-[#52627a]">{selected.vendorEmail}</p>
									</div>
									<div class="text-right">
										<p class="font-mono text-[11px] font-semibold">{selected.invoiceNumber}</p>
										<p class="text-[11px] text-[#52627a]">Due {selected.dueDate}</p>
									</div>
								</div>
							</div>

							<div
								class="mt-4 rounded-control p-2.5 transition-colors {activeRegion === 'items'
									? 'bg-[#e8f0ff] ring-2 ring-[#1d4ed8]'
									: ''}"
							>
								<table class="w-full text-left text-xs">
									<thead>
										<tr class="border-b border-[#dce3ef] text-[10px] uppercase text-[#52627a]">
											<th class="pb-1.5 pr-3 font-medium">Description</th>
											<th class="pb-1.5 px-2.5 text-right font-medium">Qty</th>
											<th class="pb-1.5 pl-2.5 text-right font-medium">Amount</th>
										</tr>
									</thead>
									<tbody class="divide-y divide-[#e9eef7]">
										{#each selected.lineItems as li (li.description)}
											<tr>
												<td class="py-2 pr-3">{li.description}</td>
												<td class="py-2 px-2.5 text-right font-mono tabular-nums">{li.qty}</td>
												<td class="py-2 pl-2.5 text-right font-mono tabular-nums whitespace-nowrap">{formatUsd(li.amount)}</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>

							<div
								class="mt-3 ml-auto max-w-[220px] rounded-control p-2.5 text-xs transition-colors {activeRegion ===
								'totals'
									? 'bg-[#fef3c7]/80 ring-2 ring-[#b45309]'
									: ''}"
							>
								<div class="flex justify-between py-0.5 text-[#52627a]">
									<span>Subtotal</span>
									<span class="font-mono tabular-nums">{formatUsd(selected.subtotal)}</span>
								</div>
								<div class="flex justify-between py-0.5 text-[#52627a]">
									<span>Tax</span>
									<span class="font-mono tabular-nums">{formatUsd(selected.tax)}</span>
								</div>
								<div class="mt-1 flex justify-between border-t border-[#cbd5e1] pt-1.5 font-semibold text-[#0b1220]">
									<span>Total</span>
									<span class="font-mono tabular-nums">{formatUsd(selected.total)}</span>
								</div>
							</div>

							<div
								class="mt-4 rounded-control border p-2.5 text-xs transition-colors {activeRegion === 'bank'
									? hasBankChange
										? 'border-[#b45309] bg-[#fef3c7] ring-2 ring-[#b45309]'
										: 'border-[#1d4ed8] bg-[#e8f0ff] ring-2 ring-[#1d4ed8]'
									: hasBankChange
										? 'border-[#e5b869] bg-[#fef3c7]/60'
										: 'border-[#dce3ef] bg-[#f4f6fa]'}"
							>
								<p class="text-[10px] font-semibold uppercase tracking-wide text-[#52627a]">
									Payment bank account
								</p>
								<p class="mt-0.5 font-mono text-xs font-medium text-[#0b1220]">
									Account ending in •••• {selected.ibanLast4}
								</p>
								{#if hasBankChange}
									<p class="mt-1 text-[11px] font-medium text-[#92400e]">
										Previously •••• {selected.previousIbanLast4}. Verify with vendor
									</p>
								{/if}
							</div>
						</div>

						<!-- Right checklist in plain English -->
						<div class="flex flex-col justify-between gap-5">
							<div>
								<div
									class="rounded-card border p-4 {selected.status === 'approved'
										? 'border-[var(--ds-spruce-border)] bg-spruce-soft/50'
										: 'border-amber-border bg-amber-soft/50'}"
								>
									<p class="text-sm font-semibold text-ink">{selected.headlineNote}</p>
									<p class="mt-1 text-xs leading-relaxed text-ink-secondary">
										{selected.reasonDetail}
									</p>
								</div>

								<p class="mt-5 text-xs font-medium text-ink-muted">
									Click any check below to highlight it on the invoice:
								</p>
								<ul class="mt-2.5 space-y-2">
									{#each selected.checks as chk (chk.label)}
										<li>
											<button
												type="button"
												onclick={() => (activeRegion = chk.regionId ?? null)}
												class="flex w-full items-start gap-2.5 rounded-control border p-3 text-left transition-colors {activeRegion ===
												chk.regionId
													? 'border-spruce bg-elevated'
													: 'border-line bg-surface hover:bg-elevated/60'}"
											>
												{#if chk.status === 'pass'}
													<CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 text-spruce-ink" aria-hidden="true" />
												{:else if chk.status === 'warn'}
													<AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 text-amber-accent" aria-hidden="true" />
												{:else}
													<ShieldAlert class="mt-0.5 h-4 w-4 shrink-0 text-danger" aria-hidden="true" />
												{/if}
												<span>
													<span class="block text-sm font-medium text-ink">{chk.label}</span>
													<span class="mt-0.5 block text-xs text-ink-muted">{chk.detail}</span>
												</span>
											</button>
										</li>
									{/each}
								</ul>
							</div>

							<!-- Action buttons -->
							{#if selected.status !== 'approved'}
								<div class="flex flex-wrap gap-2.5 border-t border-line pt-4">
									<button
										type="button"
										onclick={requestApprove}
										class="ds-press btn-primary inline-flex min-h-[44px] flex-1 items-center justify-center gap-2 whitespace-nowrap rounded-control px-4 text-sm font-semibold"
									>
										<CheckCircle2 class="h-4 w-4 shrink-0" aria-hidden="true" />
										Approve invoice
									</button>
									<button
										type="button"
										onclick={() => (blockConfirmOpen = true)}
										class="ds-press inline-flex min-h-[44px] items-center justify-center gap-1.5 whitespace-nowrap rounded-control border border-danger-border bg-danger-soft/50 px-4 text-sm font-medium text-danger hover:bg-danger-soft"
									>
										<ShieldAlert class="h-4 w-4 shrink-0" aria-hidden="true" />
										Block file
									</button>
								</div>
							{:else}
								<div class="rounded-control border border-[var(--ds-spruce-border)] bg-spruce-soft/40 px-4 py-3 text-xs font-medium text-spruce-ink">
									Already approved and included in your CSV ledger export.
								</div>
							{/if}
						</div>
					</div>

					<!-- Optional progressive-disclosure Technical Execution Details -->
					<div class="mt-6 border-t border-line pt-4">
						<button
							type="button"
							onclick={() => (showTech = !showTech)}
							class="inline-flex items-center gap-2 text-xs font-medium text-ink-muted hover:text-ink"
						>
							<Code2 class="h-3.5 w-3.5" aria-hidden="true" />
							Technical execution details (optional)
							<ChevronDown
								class="h-3.5 w-3.5 transition-transform {showTech || workspace.data.developerView ? 'rotate-180' : ''}"
								aria-hidden="true"
							/>
						</button>
						{#if showTech || workspace.data.developerView}
							<dl class="mt-3 grid grid-cols-1 gap-3 rounded-control border border-line bg-elevated/70 p-4 font-mono text-xs sm:grid-cols-3">
								<div>
									<dt class="text-ink-muted">Isolated workspace</dt>
									<dd class="mt-0.5 text-ink">{selected.technicalProof.spriteId}</dd>
								</div>
								<div>
									<dt class="text-ink-muted">Runtime &amp; AI cost</dt>
									<dd class="mt-0.5 text-spruce-ink">
										{selected.technicalProof.executionMs}ms · ${selected.technicalProof.aiCostUsd.toFixed(2)} LLM
									</dd>
								</div>
								<div>
									<dt class="text-ink-muted">Saved rule &amp; AST check</dt>
									<dd class="mt-0.5 text-ink">
										{selected.technicalProof.skillName} ({selected.technicalProof.skillVersion}) · {selected.technicalProof.astCheck}
									</dd>
								</div>
								<div class="sm:col-span-2">
									<dt class="text-ink-muted">Network policy</dt>
									<dd class="mt-0.5 text-ink">{selected.technicalProof.networkPolicy}</dd>
								</div>
								<div>
									<dt class="text-ink-muted">Pinned SHA-256</dt>
									<dd class="mt-0.5 truncate text-ink">{selected.technicalProof.sha256}</dd>
								</div>
							</dl>
						{/if}
					</div>
				</div>
			{/if}
		</div>
	{/if}
</div>

<ConfirmDialog
	bind:open={approveConfirmOpen}
	title={`Approve ${selected?.invoiceNumber ?? 'invoice'}?`}
	description={hasBankChange
		? `Confirm you verified the changed bank account (•••• ${selected?.ibanLast4}) with ${selected?.vendor} before approving ${formatUsd(selected?.total ?? 0)}.`
		: `Confirm you reviewed ${selected?.vendor} (${formatUsd(selected?.total ?? 0)}) and want it added to your Approved Ledger.`}
	confirmLabel="Yes, approve invoice"
	tone="primary"
	onConfirm={() => {
		if (selected) workspace.approveInvoice(selected.id);
	}}
/>

<ConfirmDialog
	bind:open={blockConfirmOpen}
	title={`Move ${selected?.fileName ?? 'file'} to Blocked Files?`}
	description="This stops the invoice from entering your ledger until your team decides it is safe."
	confirmLabel="Move to Blocked Files"
	tone="danger"
	onConfirm={() => {
		if (selected) workspace.sendToBlocked(selected.id, 'Manually held during Finance review');
	}}
/>

<InvoiceEditorModal bind:open={editOpen} invoice={selected} />
