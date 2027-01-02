<script lang="ts">
	import { CheckCircle2, Pencil, Plus, RotateCcw, Trash2, X } from '@lucide/svelte';
	import AppIcon, { type AppIconKey } from '$lib/components/AppIcon.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import ModeToggle from '$lib/components/ModeToggle.svelte';
	import ThemeToggle from '$lib/components/ThemeToggle.svelte';
	import { workspace } from '$lib/stores/workspace.svelte';
	import type { TeamMember } from '$lib/types';

	let tab = $state<'connection' | 'team' | 'privacy'>('connection');
	let resetOpen = $state(false);

	// Workspace & Profile update state
	let wsName = $state(workspace.activePersona.workspaceName);
	let profileName = $state(workspace.activePersona.name);
	let profileRole = $state(workspace.activePersona.role);

	$effect(() => {
		wsName = workspace.activePersona.workspaceName;
		profileName = workspace.activePersona.name;
		profileRole = workspace.activePersona.role;
	});

	function saveProfile(e: SubmitEvent) {
		e.preventDefault();
		workspace.updateWorkspaceProfile({
			workspaceName: wsName,
			name: profileName,
			role: profileRole
		});
	}

	// Team Member CRUD modal state
	let memberOpen = $state(false);
	let memberDlg = $state<HTMLDialogElement | null>(null);
	let editingMember = $state<TeamMember | null>(null);
	let mName = $state('');
	let mEmail = $state('');
	let mRole = $state<TeamMember['role']>('Approver');
	let mTwoFactor = $state(true);

	let deleteMemberTarget = $state<TeamMember | null>(null);
	let deleteMemberOpen = $state(false);

	function openAddMember() {
		editingMember = null;
		mName = '';
		mEmail = '';
		mRole = 'Approver';
		mTwoFactor = true;
		memberOpen = true;
	}

	function openEditMember(member: TeamMember) {
		editingMember = member;
		mName = member.name;
		mEmail = member.email;
		mRole = member.role;
		mTwoFactor = member.twoFactor;
		memberOpen = true;
	}

	function submitMember(e: SubmitEvent) {
		e.preventDefault();
		if (!mName.trim() || !mEmail.trim()) return;
		if (editingMember) {
			workspace.updateTeamMember(editingMember.id, {
				name: mName,
				email: mEmail,
				role: mRole,
				twoFactor: mTwoFactor
			});
		} else {
			workspace.addTeamMember({
				name: mName,
				email: mEmail,
				role: mRole,
				twoFactor: mTwoFactor
			});
		}
		memberOpen = false;
	}

	$effect(() => {
		const dlg = memberDlg;
		if (!dlg) return;
		if (memberOpen && !dlg.open) dlg.showModal();
		else if (!memberOpen && dlg.open) dlg.close();
	});
</script>

<div class="space-y-6">
	<div>
		<h1 class="font-display text-4xl text-ink">Settings</h1>
		<p class="mt-1 text-sm text-ink-secondary">
			Manage your Box connection, team access, theme, and honest privacy disclosures.
		</p>
	</div>

	<div class="flex flex-wrap gap-1 border-b border-line" role="tablist">
		{#each [
			{ id: 'connection', label: 'Box Connection', icon: 'folders' as AppIconKey },
			{ id: 'team', label: 'Team & Roles', icon: 'users' as AppIconKey },
			{ id: 'privacy', label: 'Privacy & Limits', icon: 'lock' as AppIconKey }
		] as t (t.id)}
			<button
				type="button"
				role="tab"
				aria-selected={tab === t.id}
				onclick={() => (tab = t.id as typeof tab)}
				class="inline-flex items-center gap-2 border-b-2 px-4 py-2.5 text-sm font-medium transition-colors {tab ===
				t.id
					? 'border-spruce text-spruce-ink'
					: 'border-transparent text-ink-muted hover:text-ink'}"
			>
				<AppIcon name={t.icon} size={20} />
				{t.label}
			</button>
		{/each}
	</div>

	{#if tab === 'connection'}
		<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
			<section class="rounded-panel border border-line bg-surface p-6 shadow-xs">
				<div class="flex items-start justify-between gap-3">
					<div>
						<h2 class="text-base font-semibold text-ink">Box Cloud Storage</h2>
						<p class="mt-0.5 text-xs text-ink-muted">Connected via isolated Fly.io Sprites Connector</p>
					</div>
					<span class="inline-flex items-center gap-1 rounded-full bg-spruce-soft px-2.5 py-0.5 text-xs font-medium text-spruce-ink">
						<CheckCircle2 class="h-3.5 w-3.5" aria-hidden="true" />
						Connected
					</span>
				</div>
				<p class="mt-4 text-sm leading-relaxed text-ink-secondary">
					Your Box password and access tokens stay outside the folder-checking room. Delete, share,
					and admin actions are disabled.
				</p>
				<p class="mt-3 rounded-control bg-amber-soft/60 px-3 py-2 text-xs text-amber-accent">
					Scope disclosure: Box currently issues a root read/write token (not folder-only). Upload
					limit 50 MiB, download limit 64 MiB.
				</p>
			</section>

			<section class="rounded-panel border border-line bg-surface p-6 shadow-xs">
				<h2 class="text-base font-semibold text-ink">Appearance &amp; Demo Controls</h2>
				<p class="mt-1 text-xs text-ink-muted">
					Choose how DropSprite looks on this device, or restore the sample JSON dataset.
				</p>
				<div class="mt-5 flex flex-wrap items-center justify-between gap-4 border-b border-line pb-4">
					<div>
						<p class="text-sm font-medium text-ink">Display mode</p>
						<p class="text-xs text-ink-muted">Festive is the default for Hack-mas.</p>
					</div>
					<ModeToggle />
				</div>
				<div class="mt-4 flex flex-wrap items-center justify-between gap-4 border-b border-line pb-4">
					<div>
						<p class="text-sm font-medium text-ink">Color theme</p>
						<p class="text-xs text-ink-muted">Picking one switches to Normal mode.</p>
					</div>
					<ThemeToggle />
				</div>
				<div class="mt-4 flex items-center justify-between gap-4">
					<div>
						<p class="text-sm font-medium text-ink">Reset sample workspace</p>
						<p class="text-xs text-ink-muted">Refreshing the page also resets everything cleanly.</p>
					</div>
					<button
						type="button"
						onclick={() => (resetOpen = true)}
						class="ds-press inline-flex min-h-[38px] items-center gap-1.5 rounded-control border border-danger-border bg-danger-soft/50 px-3.5 text-xs font-medium text-danger hover:bg-danger-soft"
					>
						<RotateCcw class="h-3.5 w-3.5" aria-hidden="true" />
						Reset
					</button>
				</div>
			</section>

			<section class="rounded-panel border border-line bg-surface p-6 shadow-xs lg:col-span-2">
				<h2 class="text-base font-semibold text-ink">Workspace &amp; Profile</h2>
				<p class="mt-0.5 text-xs text-ink-muted">
					Edit how your workspace name and active user profile appear across the dashboard.
				</p>
				<form onsubmit={saveProfile} class="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-3">
					<div>
						<label for="ws-name" class="mb-1 block text-xs font-medium text-ink">Workspace name</label>
						<input
							id="ws-name"
							type="text"
							required
							bind:value={wsName}
							class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-brand"
						/>
					</div>
					<div>
						<label for="prof-name" class="mb-1 block text-xs font-medium text-ink">Your full name</label>
						<input
							id="prof-name"
							type="text"
							required
							bind:value={profileName}
							class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-brand"
						/>
					</div>
					<div>
						<label for="prof-role" class="mb-1 block text-xs font-medium text-ink">Your role</label>
						<input
							id="prof-role"
							type="text"
							required
							bind:value={profileRole}
							class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-brand"
						/>
					</div>
					<div class="flex justify-end sm:col-span-3">
						<button
							type="submit"
							class="ds-press btn-primary inline-flex min-h-[40px] items-center rounded-control px-4 text-xs font-semibold"
						>
							Save profile
						</button>
					</div>
				</form>
			</section>
		</div>
	{:else if tab === 'team'}
		<section class="overflow-hidden rounded-panel border border-line bg-surface shadow-xs">
			<div class="flex flex-wrap items-center justify-between gap-3 border-b border-line px-5 py-4">
				<div>
					<h2 class="text-base font-semibold text-ink">
						Team members ({workspace.data.teamMembers.length})
					</h2>
					<p class="mt-0.5 text-xs text-ink-muted">
						Add Finance approvers, edit roles, or revoke workspace access anytime.
					</p>
				</div>
				<button
					type="button"
					onclick={openAddMember}
					class="ds-press btn-primary inline-flex min-h-[38px] items-center gap-1.5 rounded-control px-3.5 text-xs font-semibold"
				>
					<Plus class="h-3.5 w-3.5" aria-hidden="true" />
					Add team member
				</button>
			</div>
			<div class="overflow-x-auto">
				<table class="w-full min-w-[640px] text-left text-sm">
					<thead>
						<tr class="border-b border-line bg-elevated/70 text-xs font-medium text-ink-muted">
							<th class="px-5 py-3">Member</th>
							<th class="px-4 py-3">Role</th>
							<th class="px-4 py-3">2-Step Sign-in</th>
							<th class="px-4 py-3">Last active</th>
							<th class="px-5 py-3 text-right">Actions</th>
						</tr>
					</thead>
					<tbody class="divide-y divide-line">
						{#each workspace.data.teamMembers as m (m.id)}
							<tr>
								<td class="px-5 py-3.5">
									<div class="flex items-center gap-3">
										<span class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-spruce-soft text-xs font-semibold text-spruce-ink">
											{m.initials}
										</span>
										<div class="min-w-0">
											<p class="truncate font-medium text-ink">{m.name}</p>
											<p class="truncate text-xs text-ink-muted">{m.email}</p>
										</div>
									</div>
								</td>
								<td class="px-4 py-3.5 text-xs font-medium text-ink-secondary">{m.role}</td>
								<td class="px-4 py-3.5">
									{#if m.twoFactor}
										<span class="inline-flex items-center gap-1 rounded-full bg-spruce-soft px-2.5 py-0.5 text-xs font-medium text-spruce-ink">
											<CheckCircle2 class="h-3 w-3" aria-hidden="true" />
											Enabled
										</span>
									{:else}
										<span class="inline-flex items-center gap-1 rounded-full bg-amber-soft px-2.5 py-0.5 text-xs font-medium text-amber-accent">
											Pending
										</span>
									{/if}
								</td>
								<td class="px-4 py-3.5 text-xs text-ink-muted">{m.lastActive}</td>
								<td class="px-5 py-3.5">
									<div class="flex items-center justify-end gap-1.5">
										<button
											type="button"
											onclick={() => openEditMember(m)}
											aria-label={`Edit ${m.name}`}
											class="inline-flex h-8 w-8 items-center justify-center rounded-control border border-line bg-surface text-ink-secondary hover:bg-elevated hover:text-ink"
										>
											<Pencil class="h-3.5 w-3.5" aria-hidden="true" />
										</button>
										<button
											type="button"
											onclick={() => {
												deleteMemberTarget = m;
												deleteMemberOpen = true;
											}}
											aria-label={`Remove ${m.name}`}
											class="inline-flex h-8 w-8 items-center justify-center rounded-control border border-line bg-surface text-ink-secondary hover:border-danger-border hover:bg-danger-soft hover:text-danger"
										>
											<Trash2 class="h-3.5 w-3.5" aria-hidden="true" />
										</button>
									</div>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		</section>
	{:else}
		<section class="rounded-panel border border-line bg-surface p-6 shadow-xs">
			<h2 class="text-base font-semibold text-ink">Honest security &amp; privacy summary</h2>
			<p class="mt-2 text-sm leading-relaxed text-ink-secondary">
				We prefer clear facts over marketing claims. Here is what our architecture guarantees today
				and what is still on our roadmap:
			</p>
			<div class="mt-5 grid grid-cols-1 gap-4 md:grid-cols-2">
				<div class="rounded-card border border-[var(--ds-spruce-border)] bg-spruce-soft/40 p-4">
					<h3 class="text-sm font-semibold text-spruce-ink">Protected today</h3>
					<ul class="mt-2 space-y-1.5 text-xs leading-relaxed text-ink-secondary">
						<li>• Box API tokens never enter the room where PDFs are opened.</li>
						<li>• Outbound internet is blocked by default inside each check workspace.</li>
						<li>• Suspicious text and Excel formulas stop in Blocked Files for human review.</li>
						<li>• Repeat invoices run exact math locally with $0 AI calls.</li>
					</ul>
				</div>
				<div class="rounded-card border border-amber-border bg-amber-soft/40 p-4">
					<h3 class="text-sm font-semibold text-amber-accent">Current honest limitations</h3>
					<ul class="mt-2 space-y-1.5 text-xs leading-relaxed text-ink-secondary">
						<li>• Hosted Fly.io Sprites 2 currently runs in Virginia (US-East) only.</li>
						<li>• SOC 2 Type II and EU DPA coverage are not yet issued for Sprites 2.</li>
						<li>• Box native connector requires root read/write scope (deletes stay blocked).</li>
						<li>• First-time layout learning sends extracted text to an AI provider once.</li>
					</ul>
				</div>
			</div>
		</section>
	{/if}
</div>

<!-- Add / Edit Team Member Dialog -->
<dialog
	bind:this={memberDlg}
	onclose={() => (memberOpen = false)}
	onclick={(e) => {
		if (e.target === memberDlg) memberOpen = false;
	}}
	aria-labelledby="member-dlg-title"
	class="w-[min(94vw,460px)]"
>
	<div class="rounded-panel border border-line bg-surface p-6 shadow-float">
		<div class="flex items-start justify-between gap-4">
			<div>
				<h2 id="member-dlg-title" class="text-lg font-semibold text-ink">
					{editingMember ? `Edit ${editingMember.name}` : 'Add team member'}
				</h2>
				<p class="mt-0.5 text-xs text-ink-muted">
					Assign a role so teammates only get the permissions they need.
				</p>
			</div>
			<button
				type="button"
				onclick={() => (memberOpen = false)}
				aria-label="Close member dialog"
				class="shrink-0 rounded-chip p-1 text-ink-muted hover:bg-elevated hover:text-ink"
			>
				<X class="h-4 w-4" aria-hidden="true" />
			</button>
		</div>

		<form onsubmit={submitMember} class="mt-5 space-y-4">
			<div>
				<label for="tm-name" class="mb-1 block text-xs font-medium text-ink">Full name</label>
				<input
					id="tm-name"
					type="text"
					required
					bind:value={mName}
					placeholder="Nadia Kusuma"
					class="w-full rounded-control border border-line-strong/40 bg-surface px-3.5 py-2 text-sm text-ink outline-none focus:border-brand"
				/>
			</div>
			<div>
				<label for="tm-email" class="mb-1 block text-xs font-medium text-ink">Work email</label>
				<input
					id="tm-email"
					type="email"
					required
					bind:value={mEmail}
					placeholder="nadia@meridianfoods.example"
					class="w-full rounded-control border border-line-strong/40 bg-surface px-3.5 py-2 text-sm text-ink outline-none focus:border-brand"
				/>
			</div>
			<div>
				<label for="tm-role" class="mb-1 block text-xs font-medium text-ink">Role</label>
				<select
					id="tm-role"
					bind:value={mRole}
					class="w-full rounded-control border border-line-strong/40 bg-surface px-3.5 py-2 text-sm text-ink outline-none focus:border-brand"
				>
					<option value="Owner">Owner</option>
					<option value="Approver">Approver</option>
					<option value="Auditor (Read-Only)">Auditor (Read-Only)</option>
				</select>
			</div>
			<label class="flex cursor-pointer items-center gap-2.5 rounded-control border border-line bg-canvas p-3 text-xs font-medium text-ink">
				<input
					type="checkbox"
					bind:checked={mTwoFactor}
					class="h-4 w-4 rounded accent-[#1d4ed8]"
				/>
				Require 2-Step Sign-in (recommended)
			</label>
			<div class="flex justify-end gap-2.5 pt-2">
				<button
					type="button"
					onclick={() => (memberOpen = false)}
					class="min-h-[42px] rounded-control border border-line-strong/40 bg-surface px-4 text-sm font-medium text-ink hover:bg-elevated"
				>
					Cancel
				</button>
				<button
					type="submit"
					class="btn-primary min-h-[42px] rounded-control px-5 text-sm font-semibold"
				>
					{editingMember ? 'Save changes' : 'Add member'}
				</button>
			</div>
		</form>
	</div>
</dialog>

<ConfirmDialog
	bind:open={deleteMemberOpen}
	title={`Remove ${deleteMemberTarget?.name ?? 'member'}?`}
	description="They will lose access to this workspace and pending approvals immediately. You can add them again anytime."
	confirmLabel="Remove member"
	tone="danger"
	onConfirm={() => {
		if (deleteMemberTarget) workspace.deleteTeamMember(deleteMemberTarget.id);
	}}
/>

<ConfirmDialog
	bind:open={resetOpen}
	title="Reset demo workspace?"
	description="All changes made during this session will revert cleanly back to the default sample JSON."
	confirmLabel="Reset data"
	tone="danger"
	onConfirm={() => workspace.resetDemoData()}
/>
