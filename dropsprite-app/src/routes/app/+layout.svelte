<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import type { Snippet } from 'svelte';
	import {
		Code2,
		LogOut,
		Menu,
		Plus,
		RotateCcw,
		X
	} from '@lucide/svelte';
	import BrandMark from '$lib/components/BrandMark.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import DropFileModal from '$lib/components/DropFileModal.svelte';
	import SidebarIcon, { type SidebarIconKey } from '$lib/components/SidebarIcon.svelte';
	import ModeToggle from '$lib/components/ModeToggle.svelte';
	import ThemeToggle from '$lib/components/ThemeToggle.svelte';
	import { workspace } from '$lib/stores/workspace.svelte';
	import type { InvoiceRecord } from '$lib/types';

	interface NavItem {
		href: string;
		label: string;
		icon: SidebarIconKey;
		badge: number;
		urgent: boolean;
	}

	let { children }: { children: Snippet } = $props();
	const pathname = $derived(page.url.pathname);

	let mobileOpen = $state(false);
	let drawerEl = $state<HTMLDialogElement | null>(null);
	let dropOpen = $state(false);
	let resetConfirmOpen = $state(false);
	let signOutConfirmOpen = $state(false);

	const navGroups = $derived<{ label: string; items: NavItem[] }[]>([
		{
			label: 'Workspace',
			items: [
				{ href: '/app', label: 'Overview', icon: 'overview', badge: 0, urgent: false },
				{
					href: '/app/review',
					label: 'Review & Approve',
					icon: 'review',
					badge: workspace.pendingReviewCount,
					urgent: workspace.pendingReviewCount > 0
				},
				{ href: '/app/folders', label: 'My Files', icon: 'folders', badge: 0, urgent: false },
				{ href: '/app/ledger', label: 'Approved Ledger', icon: 'ledger', badge: 0, urgent: false }
			]
		},
		{
			label: 'Protection',
			items: [
				{
					href: '/app/blocked',
					label: 'Blocked Files',
					icon: 'blocked',
					badge: workspace.blockedCount,
					urgent: workspace.blockedCount > 0
				},
				{ href: '/app/automations', label: 'Saved Automations', icon: 'automations', badge: 0, urgent: false }
			]
		},
		{
			label: 'Account',
			items: [
				{ href: '/app/activity', label: 'Activity Log', icon: 'activity', badge: 0, urgent: false },
				{ href: '/app/settings', label: 'Settings', icon: 'settings', badge: 0, urgent: false }
			]
		}
	]);

	$effect(() => {
		const disconnect = workspace.initBackend();
		return () => {
			disconnect?.();
		};
	});

	$effect(() => {
		const dlg = drawerEl;
		if (!dlg) return;
		if (mobileOpen && !dlg.open) dlg.showModal();
		else if (!mobileOpen && dlg.open) dlg.close();
	});

	function isActive(href: string): boolean {
		if (href === '/app') return pathname === '/app';
		return pathname.startsWith(href);
	}

	function handleDropResult(record: InvoiceRecord) {
		if (record.status === 'blocked') goto('/app/blocked');
		else if (record.status === 'needs_review') goto('/app/review');
		else goto('/app/ledger');
	}
</script>

<div class="flex min-h-screen bg-canvas text-ink">
	<!-- Desktop sidebar -->
	<aside class="sticky top-0 hidden h-screen w-[256px] shrink-0 flex-col border-r border-line bg-surface lg:flex">
		<div class="flex h-16 items-center justify-between border-b border-line px-5">
			<a href="/" class="inline-flex items-center gap-2.5 text-ink">
				<BrandMark size={28} />
				<span class="text-sm font-semibold tracking-tight">DropSprite</span>
			</a>
			<span
				title={workspace.connectionLabel}
				class="rounded-chip px-2 py-0.5 text-[11px] font-medium {workspace.backendMode === 'live'
					? 'bg-spruce-soft text-spruce-ink'
					: 'bg-elevated text-ink-secondary'}"
			>
				{workspace.backendMode === 'live' ? 'Live API' : 'Sandbox'}
			</span>
		</div>

		<nav aria-label="Dashboard navigation" class="flex-1 overflow-y-auto px-3 py-4">
			{#each navGroups as group (group.label)}
				<div class="mb-5 last:mb-0">
					<p class="mb-1.5 px-3 text-[11px] font-semibold uppercase tracking-[0.06em] text-ink-muted">
						{group.label}
					</p>
					<ul class="space-y-0.5">
						{#each group.items as item (item.href)}
							{const active = $derived(isActive(item.href))}
							<li>
								<a
									href={item.href}
									aria-current={active ? 'page' : undefined}
									class="group flex h-10 items-center gap-2.5 rounded-control px-3 text-sm font-medium transition-colors {active
										? 'bg-spruce-soft text-spruce-ink'
										: 'text-ink-secondary hover:bg-elevated hover:text-ink'}"
								>
									<SidebarIcon name={item.icon} {active} size={22} />
									<span class="flex-1 truncate">{item.label}</span>
									{#if item.badge > 0}
										<span
											class="rounded-full px-1.5 py-0.5 font-mono text-[11px] font-medium tabular-nums {item.href ===
											'/app/blocked'
												? 'bg-danger-soft text-danger'
												: 'bg-amber-soft text-amber-accent'}"
										>
											{item.badge}
										</span>
									{/if}
								</a>
							</li>
						{/each}
					</ul>
				</div>
			{/each}
		</nav>

		<div class="space-y-3 border-t border-line p-3">
			<div class="rounded-control border border-line bg-canvas/80 px-3 py-2.5">
				<div class="flex items-center justify-between text-[11px]">
					<span class="font-medium text-ink-secondary">Box Cloud Storage</span>
					<span class="font-mono text-ink-muted">{workspace.totalCheckedThisMonth} files</span>
				</div>
				<div class="mt-1.5 h-1.5 w-full overflow-hidden rounded-full bg-elevated">
					<div class="h-full w-[38%] rounded-full bg-brand"></div>
				</div>
				<p class="mt-1 text-[10px] text-ink-muted">1.9 GB of 5 GB synced · Smart Shield on</p>
			</div>

			<div class="flex items-center gap-2.5 rounded-control bg-elevated/70 p-2.5">
				<span class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-spruce text-xs font-semibold text-white">
					{workspace.activePersona.initials}
				</span>
				<div class="min-w-0 flex-1">
					<p class="truncate text-xs font-semibold text-ink">{workspace.activePersona.name}</p>
					<p class="truncate text-[11px] text-ink-muted">{workspace.activePersona.role}</p>
				</div>
				<button
					type="button"
					onclick={() => (signOutConfirmOpen = true)}
					aria-label="Sign out"
					title="Sign out"
					class="rounded-chip p-1.5 text-ink-muted hover:bg-surface hover:text-danger"
				>
					<LogOut class="h-3.5 w-3.5" aria-hidden="true" />
				</button>
			</div>
		</div>
	</aside>

	<!-- Mobile drawer -->
	<dialog
		bind:this={drawerEl}
		onclose={() => (mobileOpen = false)}
		onclick={(e) => {
			if (e.target === drawerEl) mobileOpen = false;
		}}
		class="ds-drawer-left"
		aria-label="Navigation menu"
	>
		<div class="flex h-full flex-col bg-surface p-4 shadow-float">
			<div class="flex items-center justify-between border-b border-line pb-3">
				<a href="/" class="inline-flex items-center gap-2 font-semibold text-ink">
					<BrandMark size={26} />
					DropSprite
				</a>
				<button
					type="button"
					onclick={() => (mobileOpen = false)}
					aria-label="Close navigation"
					class="rounded-chip p-1.5 text-ink-muted hover:bg-elevated hover:text-ink"
				>
					<X class="h-4 w-4" aria-hidden="true" />
				</button>
			</div>
			<nav class="mt-4 flex-1 overflow-y-auto">
				{#each navGroups as group (group.label)}
					<div class="mb-4">
						<p class="mb-1 px-2 text-[11px] font-semibold uppercase tracking-[0.06em] text-ink-muted">
							{group.label}
						</p>
						<ul class="space-y-0.5">
							{#each group.items as item (item.href)}
								{const active = $derived(isActive(item.href))}
								<li>
									<a
										href={item.href}
										onclick={() => (mobileOpen = false)}
										class="group flex min-h-[44px] items-center gap-2.5 rounded-control px-3 text-sm font-medium {active
											? 'bg-spruce-soft text-spruce-ink'
											: 'text-ink-secondary hover:bg-elevated'}"
									>
										<SidebarIcon name={item.icon} {active} size={22} />
										<span class="flex-1">{item.label}</span>
										{#if item.badge > 0}
											<span class="rounded-full bg-elevated px-2 py-0.5 font-mono text-xs tabular-nums">
												{item.badge}
											</span>
										{/if}
									</a>
								</li>
							{/each}
						</ul>
					</div>
				{/each}
			</nav>
			<div class="space-y-3 border-t border-line pt-3">
				<div class="flex items-center justify-between gap-2 px-1">
					<span class="text-xs font-medium text-ink-muted">Theme</span>
					<ModeToggle compact />
					<ThemeToggle compact />
				</div>
				<button
					type="button"
					onclick={() => {
						mobileOpen = false;
						signOutConfirmOpen = true;
					}}
					class="flex min-h-[44px] w-full items-center gap-2 rounded-control px-3 text-sm font-medium text-danger hover:bg-danger-soft"
				>
					<LogOut class="h-4 w-4" aria-hidden="true" />
					Sign out
				</button>
			</div>
		</div>
	</dialog>

	<!-- Main column -->
	<div class="flex min-w-0 flex-1 flex-col">
		<header class="ds-navbar sticky top-0 z-30 flex h-16 items-center justify-between gap-3 px-4 sm:px-6 lg:px-8">
			<div class="flex min-w-0 items-center gap-2.5">
				<button
					type="button"
					onclick={() => (mobileOpen = true)}
					aria-label="Open navigation"
					class="inline-flex h-10 w-10 shrink-0 items-center justify-center rounded-control border border-line bg-surface text-ink lg:hidden"
				>
					<Menu class="h-5 w-5" aria-hidden="true" />
				</button>
				<div class="min-w-0">
					<p class="truncate text-sm font-semibold text-ink">
						{workspace.activePersona.workspaceName}
					</p>
					<p class="hidden truncate text-xs text-ink-muted sm:block">
						{workspace.backendMode === 'live'
							? `${workspace.connectionLabel} connected. Changes persist in SQLite WAL.`
							: 'Sample JSON data. Refresh page anytime to reset'}
					</p>
				</div>
			</div>

			<div class="flex items-center gap-2">
				<button
					type="button"
					onclick={() => workspace.toggleDeveloperView()}
					aria-pressed={workspace.data.developerView}
					title="Show optional technical details for engineers and Hack-mas judges"
					class="ds-press hidden h-9 items-center gap-1.5 rounded-control border px-3 text-xs font-medium xl:inline-flex {workspace
						.data.developerView
						? 'border-spruce bg-spruce-soft text-spruce-ink'
						: 'border-line bg-surface text-ink-secondary hover:bg-elevated hover:text-ink'}"
				>
					<Code2 class="h-3.5 w-3.5" aria-hidden="true" />
					{workspace.data.developerView ? 'Developer View: On' : 'Developer View'}
				</button>

				<button
					type="button"
					onclick={() => (resetConfirmOpen = true)}
					title="Reset sample data"
					aria-label="Reset sample data"
					class="ds-press inline-flex h-9 shrink-0 items-center gap-1.5 rounded-control border border-line bg-surface px-2.5 text-xs font-medium text-ink-secondary hover:bg-elevated hover:text-ink"
				>
					<RotateCcw class="h-3.5 w-3.5" aria-hidden="true" />
					<span class="hidden sm:inline">Reset</span>
				</button>

				<div class="hidden items-center gap-2 sm:flex">
					<ModeToggle compact />
					<ThemeToggle compact />
				</div>

				<button
					type="button"
					onclick={() => (dropOpen = true)}
					class="ds-press btn-primary inline-flex h-9 shrink-0 items-center gap-1.5 whitespace-nowrap rounded-control px-3 text-xs font-semibold sm:px-3.5 sm:text-sm"
				>
					<Plus class="h-4 w-4 shrink-0" aria-hidden="true" />
					<span class="sm:hidden">Drop</span>
					<span class="hidden sm:inline">Drop a File</span>
				</button>
			</div>
		</header>

		{#if workspace.data.developerView}
			<div class="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--ds-spruce-border)] bg-spruce-soft/70 px-4 py-2 text-xs text-spruce-ink sm:px-6 lg:px-8">
				<span class="font-medium">
					Developer &amp; Judge View enabled: Python rule previews, SHA-256 fingerprints, and Fly.io
					Sprite isolation details are now expanded where available.
				</span>
				<button
					type="button"
					onclick={() => workspace.toggleDeveloperView()}
					class="font-semibold underline underline-offset-2"
				>
					Back to simple view
				</button>
			</div>
		{/if}

		<main class="mx-auto w-full max-w-[1440px] flex-1 px-4 py-6 sm:px-6 lg:px-8 lg:py-8">
			{@render children()}
		</main>
	</div>
</div>

<DropFileModal bind:open={dropOpen} onResult={handleDropResult} />

<ConfirmDialog
	bind:open={resetConfirmOpen}
	title="Reset demo workspace?"
	description="This restores all sample invoices, Smart Folders, activity history, and blocked files back to their clean starting state."
	confirmLabel="Reset demo data"
	tone="danger"
	onConfirm={() => workspace.resetDemoData()}
/>

<ConfirmDialog
	bind:open={signOutConfirmOpen}
	title="Sign out of this workspace?"
	description="You will return to the sign-in screen. You can jump straight back into the demo anytime."
	confirmLabel="Sign out"
	tone="danger"
	onConfirm={() => {
		workspace.signOut();
		goto('/login');
	}}
/>
