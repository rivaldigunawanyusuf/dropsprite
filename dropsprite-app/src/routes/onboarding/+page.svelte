<script lang="ts">
	import { goto } from '$app/navigation';
	import {
		ArrowLeft,
		ArrowRight,
		Check,
		CheckCircle2,
		FolderCheck,
		Mail
	} from '@lucide/svelte';
	import AppIcon from '$lib/components/AppIcon.svelte';
	import BrandMark from '$lib/components/BrandMark.svelte';
	import ModeToggle from '$lib/components/ModeToggle.svelte';
	import ThemeToggle from '$lib/components/ThemeToggle.svelte';
	import { ensureGsap } from '$lib/motion/gsap';
	import { workspace } from '$lib/stores/workspace.svelte';

	let step = $state<1 | 2 | 3>(1);
	let panelEl = $state<HTMLDivElement | null>(null);

	let selectedStorage = $state('box');
	let folderName = $state('Q1 Vendor Invoices');
	let boxPath = $state('/Finance/Q1 Vendor Invoices');
	let approvalLimit = $state(5000);

	const availableChecks = [
		{
			id: 'math',
			label: 'Verify every line item & tax total',
			desc: 'Recalculates quantity, price, and tax down to the exact cent.'
		},
		{
			id: 'duplicate',
			label: 'Catch duplicate invoice numbers',
			desc: 'Alerts you before anyone pays the same bill twice.'
		},
		{
			id: 'bank',
			label: 'Alert me when bank details change',
			desc: 'Pauses approval whenever a vendor switches account numbers.'
		},
		{
			id: 'safety',
			label: 'Hold suspicious files for my review',
			desc: 'Stops hidden instructions and unsafe spreadsheet formulas automatically.'
		},
		{
			id: 'export',
			label: 'Keep approved CSV ledger ready',
			desc: 'Organizes verified invoices neatly for month-end export.'
		}
	];

	let selectedChecks = $state<string[]>(['math', 'duplicate', 'bank', 'safety', 'export']);

	function toggleCheck(id: string) {
		if (selectedChecks.includes(id)) {
			selectedChecks = selectedChecks.filter((c) => c !== id);
		} else {
			selectedChecks = [...selectedChecks, id];
		}
	}

	function goStep(next: 1 | 2 | 3) {
		step = next;
		if (panelEl && !window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
			ensureGsap().fromTo(
				panelEl,
				{ opacity: 0.4, y: 10 },
				{ opacity: 1, y: 0, duration: 0.3, ease: 'power3.out' }
			);
		}
	}

	function finishSetup() {
		workspace.completeOnboarding(folderName, boxPath, selectedChecks, approvalLimit);
		goto('/app');
	}
</script>

<div class="flex min-h-screen flex-col bg-canvas">
	<header class="border-b border-line bg-surface">
		<div class="mx-auto flex h-16 max-w-4xl items-center justify-between px-5 sm:px-6">
			<a href="/" class="inline-flex items-center gap-2.5 text-ink">
				<BrandMark size={28} />
				<span class="text-sm font-semibold">DropSprite Setup</span>
			</a>
			<div class="flex items-center gap-3">
				<ModeToggle compact />
				<ThemeToggle compact />
				<a href="/app" class="text-xs font-medium text-ink-muted hover:text-ink">Skip to dashboard</a>
			</div>
		</div>
	</header>

	<main class="mx-auto flex w-full max-w-3xl flex-1 flex-col justify-center px-5 py-10 sm:px-6">
		<!-- Simple 3-step indicator -->
		<ol class="mb-8 grid grid-cols-3 gap-3" aria-label="Setup steps">
			{#each [
				{ n: 1, label: 'Pick folder' },
				{ n: 2, label: 'Choose checks' },
				{ n: 3, label: 'Ready to go' }
			] as s (s.n)}
				<li class="flex flex-col gap-1.5">
					<div
						class="h-1.5 rounded-full transition-colors {step >= s.n ? 'bg-spruce' : 'bg-line'}"
					></div>
					<span class="text-xs font-medium {step >= s.n ? 'text-ink' : 'text-ink-muted'}">
						{s.n}. {s.label}
					</span>
				</li>
			{/each}
		</ol>

		<div bind:this={panelEl} class="rounded-[24px] border border-line bg-surface p-6 shadow-card sm:p-9">
			{#if step === 1}
				<h1 class="font-display text-4xl text-ink">Where do your invoices arrive?</h1>
				<p class="mt-2 text-sm text-ink-secondary">
					Connect the cloud folder your team already uses. You can pause or disconnect anytime.
				</p>

				<div class="mt-6 grid grid-cols-1 gap-3 sm:grid-cols-3">
					<button
						type="button"
						onclick={() => (selectedStorage = 'box')}
						class="ds-press flex flex-col items-start rounded-card border-2 p-4 text-left {selectedStorage ===
						'box'
							? 'border-spruce bg-spruce-soft/50'
							: 'border-line bg-surface hover:border-line-strong'}"
					>
						<AppIcon name="folders" size={38} />
						<span class="mt-3 text-sm font-semibold text-ink">Box</span>
						<span class="mt-0.5 text-xs text-spruce-ink">Ready now</span>
					</button>

					<div class="flex flex-col items-start rounded-card border border-line bg-elevated/60 p-4 text-left opacity-75">
						<span class="inline-flex h-10 w-10 items-center justify-center rounded-control bg-surface text-ink-muted">
							<FolderCheck class="h-5 w-5" aria-hidden="true" />
						</span>
						<span class="mt-3 text-sm font-semibold text-ink">Google Drive</span>
						<span class="mt-0.5 text-xs text-ink-muted">Coming next</span>
					</div>

					<div class="flex flex-col items-start rounded-card border border-line bg-elevated/60 p-4 text-left opacity-75">
						<span class="inline-flex h-10 w-10 items-center justify-center rounded-control bg-surface text-ink-muted">
							<Mail class="h-5 w-5" aria-hidden="true" />
						</span>
						<span class="mt-3 text-sm font-semibold text-ink">Email Inbox</span>
						<span class="mt-0.5 text-xs text-ink-muted">Coming next</span>
					</div>
				</div>

				<div class="mt-6 grid grid-cols-1 gap-4 sm:grid-cols-2">
					<div>
						<label for="folder-name" class="mb-1.5 block text-sm font-medium text-ink">
							Give this folder a friendly name
						</label>
						<input
							id="folder-name"
							type="text"
							bind:value={folderName}
							class="w-full rounded-control border border-line-strong/50 bg-surface px-3.5 py-2.5 text-sm text-ink outline-none focus:border-spruce focus:ring-2 focus:ring-spruce/20"
						/>
					</div>
					<div>
						<label for="box-path" class="mb-1.5 block text-sm font-medium text-ink">
							Box folder path
						</label>
						<input
							id="box-path"
							type="text"
							bind:value={boxPath}
							class="w-full rounded-control border border-line-strong/50 bg-surface px-3.5 py-2.5 text-sm text-ink outline-none focus:border-spruce focus:ring-2 focus:ring-spruce/20"
						/>
					</div>
				</div>

				<div class="mt-8 flex justify-end">
					<button
						type="button"
						onclick={() => goStep(2)}
						class="ds-press btn-primary inline-flex min-h-[46px] items-center gap-2 rounded-control px-6 text-sm font-semibold"
					>
						Choose my checks
						<ArrowRight class="h-4 w-4" aria-hidden="true" />
					</button>
				</div>
			{:else if step === 2}
				<h1 class="font-display text-4xl text-ink">What should we check for you?</h1>
				<p class="mt-2 text-sm text-ink-secondary">
					No confusing formulas. Simply switch on the protections that matter to your team.
				</p>

				<div class="mt-6 space-y-2.5">
					{#each availableChecks as chk (chk.id)}
						{const on = $derived(selectedChecks.includes(chk.id))}
						<button
							type="button"
							onclick={() => toggleCheck(chk.id)}
							aria-pressed={on}
							class="ds-press flex w-full items-start gap-3.5 rounded-card border p-4 text-left transition-colors {on
								? 'border-spruce bg-spruce-soft/45'
								: 'border-line bg-surface hover:bg-elevated/50'}"
						>
							<span
								class="mt-0.5 inline-flex h-5 w-5 shrink-0 items-center justify-center rounded-chip border {on
									? 'border-spruce bg-spruce text-white'
									: 'border-line-strong bg-surface'}"
							>
								{#if on}<Check class="h-3.5 w-3.5" aria-hidden="true" />{/if}
							</span>
							<span>
								<span class="block text-sm font-semibold text-ink">{chk.label}</span>
								<span class="mt-0.5 block text-xs text-ink-secondary">{chk.desc}</span>
							</span>
						</button>
					{/each}
				</div>

				<div class="mt-5 rounded-card border border-line bg-elevated/60 p-4">
					<label for="limit-input" class="block text-sm font-medium text-ink">
						Ask for my approval when an invoice exceeds:
					</label>
					<div class="mt-2 flex items-center gap-2">
						<span class="font-mono text-sm text-ink-muted">$</span>
						<input
							id="limit-input"
							type="number"
							min="0"
							step="500"
							bind:value={approvalLimit}
							class="w-36 rounded-control border border-line-strong/50 bg-surface px-3 py-2 font-mono text-sm tabular-nums text-ink outline-none focus:border-spruce"
						/>
						<span class="text-xs text-ink-muted">USD</span>
					</div>
				</div>

				<div class="mt-8 flex items-center justify-between gap-3">
					<button
						type="button"
						onclick={() => goStep(1)}
						class="inline-flex min-h-[44px] items-center gap-1.5 rounded-control px-3 text-sm font-medium text-ink-secondary hover:bg-elevated hover:text-ink"
					>
						<ArrowLeft class="h-4 w-4" aria-hidden="true" />
						Back
					</button>
					<button
						type="button"
						onclick={() => goStep(3)}
						class="ds-press btn-primary inline-flex min-h-[46px] items-center gap-2 rounded-control px-6 text-sm font-semibold"
					>
						Review setup
						<ArrowRight class="h-4 w-4" aria-hidden="true" />
					</button>
				</div>
			{:else}
				<div class="flex flex-col items-start">
					<AppIcon name="shield-safe" size={48} />
					<h1 class="mt-4 font-display text-4xl text-ink">Your Smart Folder is ready.</h1>
					<p class="mt-2 text-sm text-ink-secondary">
						Here is a quick summary of what DropSprite will watch for you:
					</p>
				</div>

				<dl class="mt-6 divide-y divide-line rounded-card border border-line bg-elevated/50 px-5 text-sm">
					<div class="flex justify-between gap-4 py-3.5">
						<dt class="text-ink-muted">Folder name</dt>
						<dd class="font-semibold text-ink">{folderName}</dd>
					</div>
					<div class="flex justify-between gap-4 py-3.5">
						<dt class="text-ink-muted">Box location</dt>
						<dd class="font-mono text-xs text-ink">{boxPath}</dd>
					</div>
					<div class="flex justify-between gap-4 py-3.5">
						<dt class="text-ink-muted">Active safety checks</dt>
						<dd class="inline-flex items-center gap-1.5 font-semibold text-spruce-ink">
							<CheckCircle2 class="h-4 w-4" aria-hidden="true" />
							{selectedChecks.length} checks enabled
						</dd>
					</div>
					<div class="flex justify-between gap-4 py-3.5">
						<dt class="text-ink-muted">Manual approval above</dt>
						<dd class="font-mono tabular-nums font-medium text-ink">
							${Number(approvalLimit || 0).toLocaleString()}
						</dd>
					</div>
				</dl>

				<p class="mt-4 text-xs leading-relaxed text-ink-muted">
					Honest note: Box connections currently require full-folder read/write permissions (we never
					delete or share files). Demo files stay in memory until you refresh.
				</p>

				<div class="mt-8 flex items-center justify-between gap-3">
					<button
						type="button"
						onclick={() => goStep(2)}
						class="inline-flex min-h-[44px] items-center gap-1.5 rounded-control px-3 text-sm font-medium text-ink-secondary hover:bg-elevated hover:text-ink"
					>
						<ArrowLeft class="h-4 w-4" aria-hidden="true" />
						Back
					</button>
					<button
						type="button"
						onclick={finishSetup}
						class="ds-press btn-primary inline-flex min-h-[46px] items-center gap-2 rounded-control px-6 text-sm font-semibold"
					>
						Launch my workspace
						<ArrowRight class="h-4 w-4" aria-hidden="true" />
					</button>
				</div>
			{/if}
		</div>
	</main>
</div>
