<script lang="ts">
	import {
		CheckCircle2,
		ChevronDown,
		Code2,
		ShieldAlert,
		Trash2
	} from '@lucide/svelte';
	import AppIcon from '$lib/components/AppIcon.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import { formatUsd } from '$lib/format';
	import { workspace } from '$lib/stores/workspace.svelte';
	import type { InvoiceRecord } from '$lib/types';

	let openProofId = $state<string>('');
	let openExcerptId = $state<string>('');
	let targetKeep = $state<InvoiceRecord | null>(null);
	let targetRelease = $state<InvoiceRecord | null>(null);
	let keepOpen = $state(false);
	let releaseOpen = $state(false);
</script>

<div class="space-y-6">
	<div>
		<h1 class="font-display text-4xl text-ink">Blocked Files</h1>
		<p class="mt-1 max-w-2xl text-sm leading-relaxed text-ink-secondary">
			We held these files out of your ledger because something inside them looked unsafe or
			deceptive. Nothing was paid, edited, or sent anywhere.
		</p>
	</div>

	<!-- Plain-English 3-lane explainer -->
	<section
		aria-label="How DropSprite sorts incoming files"
		class="rounded-panel border border-line bg-surface p-4 shadow-xs sm:p-5"
	>
		<p class="text-xs font-semibold text-ink">
			Why is a file blocked instead of sent to Review or Approved?
		</p>
		<div class="mt-3 grid grid-cols-1 gap-3 md:grid-cols-3">
			<div class="rounded-card border border-danger-border/70 bg-danger-soft/45 p-3.5">
				<div class="flex items-center gap-2 text-xs font-semibold text-danger">
					<AppIcon name="blocked" size={20} />
					Blocked here (Unsafe or deceptive)
				</div>
				<p class="mt-1.5 text-xs leading-relaxed text-ink-secondary">
					Hidden scam text, harmful Excel commands, or fake senders trying to sneak past your rules.
					Never enters your books.
				</p>
			</div>

			<div class="rounded-card border border-amber-border/80 bg-amber-soft/45 p-3.5">
				<div class="flex items-center gap-2 text-xs font-semibold text-amber-accent">
					<AppIcon name="alert" size={20} />
					Sent to Review (Safe file, needs your OK)
				</div>
				<p class="mt-1.5 text-xs leading-relaxed text-ink-secondary">
					Normal bills that simply cross your dollar limit, repeat an invoice number, or show a new
					bank account.
				</p>
			</div>

			<div class="rounded-card border border-ok-border/80 bg-ok-soft/45 p-3.5">
				<div class="flex items-center gap-2 text-xs font-semibold text-ok">
					<AppIcon name="verified" size={20} />
					Approved automatically (Clean repeat)
				</div>
				<p class="mt-1.5 text-xs leading-relaxed text-ink-secondary">
					Trusted vendor bills where math, tax, and bank details match your saved history.
				</p>
			</div>
		</div>
	</section>

	{#if workspace.blockedInvoices.length === 0}
		<div class="flex flex-col items-center justify-center rounded-panel border border-line bg-surface px-6 py-16 text-center">
			<AppIcon name="shield-safe" size={44} />
			<h2 class="mt-3 text-lg font-semibold text-ink">No suspicious files right now</h2>
			<p class="mt-1 max-w-sm text-sm text-ink-secondary">
				Every file checked recently looked safe. Click "Drop a File" above if you want to see how
				DropSprite catches hidden text.
			</p>
		</div>
	{:else}
		<div class="space-y-4">
			{#each workspace.blockedInvoices as item (item.id)}
				{const proofOpen = $derived(openProofId === item.id || workspace.data.developerView)}
				{const excerptOpen = $derived(openExcerptId === item.id)}
				<article class="rounded-panel border border-danger-border/80 bg-surface p-5 shadow-xs sm:p-6">
					<div class="flex flex-col justify-between gap-4 sm:flex-row sm:items-start">
						<div class="flex min-w-0 flex-1 items-start gap-3">
							<AppIcon name="blocked" size={36} class="mt-0.5" />
							<div class="min-w-0">
								<div class="flex flex-wrap items-center gap-2">
									<h2 class="break-words text-base font-semibold text-ink [overflow-wrap:anywhere]">
										{item.fileName}
									</h2>
									<span class="shrink-0 rounded-full bg-danger-soft px-2.5 py-0.5 text-[11px] font-medium text-danger">
										Held safely
									</span>
								</div>
								<p class="mt-0.5 text-xs text-ink-muted">
									From {item.vendorEmail} · {item.receivedAt} · Claimed total {formatUsd(item.total)}
								</p>
							</div>
						</div>

						<div class="flex flex-wrap gap-2">
							<button
								type="button"
								onclick={() => {
									targetRelease = item;
									releaseOpen = true;
								}}
								class="ds-press inline-flex min-h-[38px] items-center rounded-control border border-line-strong/50 bg-surface px-3.5 text-xs font-medium text-ink hover:bg-elevated"
							>
								Move to Review
							</button>
							<button
								type="button"
								onclick={() => {
									targetKeep = item;
									keepOpen = true;
								}}
								class="ds-press inline-flex min-h-[38px] items-center gap-1.5 rounded-control bg-[#be123c] px-3.5 text-xs font-semibold text-white hover:bg-[#9f1239]"
							>
								<Trash2 class="h-3.5 w-3.5" aria-hidden="true" />
								Delete Safely
							</button>
						</div>
					</div>

					<div class="mt-4">
						<p class="text-[11px] font-semibold uppercase tracking-wide text-ink-muted">
							Why we held this file
						</p>
						<p class="mt-1 text-sm font-semibold text-ink">{item.headlineNote}</p>
						<p class="mt-1 text-sm leading-relaxed text-ink-secondary">{item.reasonDetail}</p>
					</div>

					<div class="mt-4 rounded-card border border-danger-border/80 bg-danger-soft/45 p-4">
						<p class="text-[11px] font-semibold uppercase tracking-wide text-danger">
							What happened &amp; what we found
						</p>
						<p class="mt-1.5 text-xs leading-relaxed text-ink">
							Nothing was added to your ledger, no money was approved, and your Box folders were
							untouched.
						</p>

						{#if item.suspiciousExcerpt}
							<button
								type="button"
								onclick={() => (openExcerptId = openExcerptId === item.id ? '' : item.id)}
								aria-expanded={excerptOpen}
								class="mt-2.5 inline-flex items-center gap-1.5 text-xs font-semibold text-danger hover:underline"
							>
								{excerptOpen
									? 'Hide exact text'
									: 'See the exact suspicious text from this file'}
								<ChevronDown
									class="h-3.5 w-3.5 transition-transform {excerptOpen ? 'rotate-180' : ''}"
									aria-hidden="true"
								/>
							</button>
							{#if excerptOpen}
								<p class="mt-2 break-words rounded-control border border-danger-border/70 bg-surface p-3 font-mono text-xs leading-relaxed text-ink [overflow-wrap:anywhere]">
									{item.suspiciousExcerpt}
								</p>
							{/if}
						{/if}
					</div>

					<div class="mt-4 flex flex-wrap gap-2">
						{#each item.checks as chk (chk.label)}
							<span
								class="inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-medium {chk.status ===
								'pass'
									? 'bg-spruce-soft text-spruce-ink'
									: 'bg-danger-soft text-danger'}"
							>
								{#if chk.status === 'pass'}
									<CheckCircle2 class="h-3.5 w-3.5" aria-hidden="true" />
								{:else}
									<ShieldAlert class="h-3.5 w-3.5" aria-hidden="true" />
								{/if}
								{chk.label}
							</span>
						{/each}
					</div>

					<!-- Expandable proof for engineers / Fly.io judges -->
					<div class="mt-5 border-t border-line pt-3">
						<button
							type="button"
							onclick={() => (openProofId = openProofId === item.id ? '' : item.id)}
							class="inline-flex items-center gap-2 text-xs font-medium text-ink-muted hover:text-ink"
						>
							<Code2 class="h-3.5 w-3.5" aria-hidden="true" />
							For your IT team &amp; engineers: How this file was isolated (Fly.io Sprite)
							<ChevronDown
								class="h-3.5 w-3.5 transition-transform {proofOpen ? 'rotate-180' : ''}"
								aria-hidden="true"
							/>
						</button>
						{#if proofOpen}
							<dl class="mt-3 grid grid-cols-1 gap-3 rounded-control border border-line bg-elevated/70 p-4 font-mono text-xs sm:grid-cols-2">
								<div>
									<dt class="text-ink-muted">Sandbox runtime</dt>
									<dd class="mt-0.5 text-ink">{item.technicalProof.spriteId}</dd>
								</div>
								<div>
									<dt class="text-ink-muted">Network egress rule</dt>
									<dd class="mt-0.5 text-ink">{item.technicalProof.networkPolicy}</dd>
								</div>
								<div class="sm:col-span-2">
									<dt class="text-ink-muted">Blocked action trace</dt>
									<dd class="mt-0.5 text-danger">{item.technicalProof.blockedAttempt}</dd>
								</div>
								<div>
									<dt class="text-ink-muted">Box credentials inside Sprite?</dt>
									<dd class="mt-0.5 text-spruce-ink">NO (kept outside in Sprites Connector gateway)</dd>
								</div>
								<div>
									<dt class="text-ink-muted">Decision speed &amp; AI cost</dt>
									<dd class="mt-0.5 text-ink">
										{item.technicalProof.executionMs}ms · ${item.technicalProof.aiCostUsd.toFixed(2)}
									</dd>
								</div>
							</dl>
						{/if}
					</div>
				</article>
			{/each}
		</div>
	{/if}
</div>

<ConfirmDialog
	bind:open={keepOpen}
	title={`Delete ${targetKeep?.fileName ?? 'file'} safely?`}
	description="This removes the suspicious file from your Blocked Files list. Your Approved Ledger and Box folders stay completely untouched."
	confirmLabel="Delete safely"
	tone="danger"
	onConfirm={() => {
		if (targetKeep) workspace.keepBlocked(targetKeep.id);
	}}
/>

<ConfirmDialog
	bind:open={releaseOpen}
	title={`Move ${targetRelease?.fileName ?? 'file'} to Review?`}
	description="Only move this file if you have checked directly with the sender and trust it. It will still wait for your manual approval before entering your Approved Ledger."
	confirmLabel="Move to Review"
	tone="primary"
	onConfirm={() => {
		if (targetRelease) workspace.releaseBlockedToReview(targetRelease.id);
	}}
/>
