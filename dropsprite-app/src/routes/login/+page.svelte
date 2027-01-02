<script lang="ts">
	import { goto } from '$app/navigation';
	import { ArrowLeft, ArrowRight, CheckCircle2, LockKeyhole, ShieldCheck } from '@lucide/svelte';
	import BrandMark from '$lib/components/BrandMark.svelte';
	import ModeToggle from '$lib/components/ModeToggle.svelte';
	import ThemeToggle from '$lib/components/ThemeToggle.svelte';
	import { workspace } from '$lib/stores/workspace.svelte';

	let email = $state('clara.lin@meridianfoods.example');
	let password = $state('demo-preview-only');
	let errorMsg = $state('');

	function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		if (!email.trim().includes('@')) {
			errorMsg = 'Please enter a valid work email address.';
			return;
		}
		errorMsg = '';
		const matched = workspace.data.personas.find(
			(p) => p.email.toLowerCase() === email.trim().toLowerCase()
		);
		if (matched) {
			workspace.signInAsPersona(matched.id);
		} else {
			workspace.signInWithForm(email.split('@')[0].replace(/[._]/g, ' '), email);
		}
		goto('/app');
	}

	function enterAs(id: string) {
		workspace.signInAsPersona(id);
		goto('/app');
	}
</script>

<div class="grid min-h-screen bg-canvas lg:grid-cols-[0.95fr_1.05fr]">
	<!-- Left showcase panel (desktop) -->
	<aside class="relative hidden flex-col overflow-hidden bg-showcase-bg p-10 text-showcase-ink lg:flex">
		<img
			src="/images/auth-3d-sculpture.webp"
			alt="Architectural 3D sculpture of cobalt glass planes, matte ceramic slabs, and a warm tangerine sphere"
			class="pointer-events-none absolute inset-x-0 bottom-0 h-[62%] w-full object-cover object-bottom"
		/>
		<div class="pointer-events-none absolute inset-0 bg-gradient-to-b from-[#070b14] via-[#070b14]/55 to-transparent"></div>

		<div class="relative z-10 flex items-center justify-between">
			<a href="/" class="inline-flex items-center gap-2.5 text-showcase-ink">
				<BrandMark size={32} inverted />
				<span class="font-display text-lg font-semibold">DropSprite</span>
			</a>
		</div>

		<div class="relative z-10 mt-14 max-w-md">
			<h1 class="font-display text-4xl font-semibold leading-[1.08] tracking-tight text-showcase-ink xl:text-5xl">
				Calm month-ends start with trusted folders.
			</h1>
			<ul class="mt-6 space-y-3 text-sm text-[#cbd5e1]">
				<li class="flex items-center gap-2.5">
					<CheckCircle2 class="h-4 w-4 shrink-0 text-[#60a5fa]" aria-hidden="true" />
					Check every line item and tax total automatically
				</li>
				<li class="flex items-center gap-2.5">
					<ShieldCheck class="h-4 w-4 shrink-0 text-[#fb923c]" aria-hidden="true" />
					Stop hidden instructions before anyone pays a bill
				</li>
			</ul>
		</div>

		<p class="relative z-10 mt-auto text-xs text-showcase-muted">
			Demo workspace runs purely in memory. Refresh anytime to reset sample invoices.
		</p>
	</aside>

	<!-- Right sign-in card -->
	<main class="flex flex-col justify-center px-5 py-10 sm:px-10">
		<div class="mx-auto w-full max-w-md">
			<div class="mb-8 flex items-center justify-between">
				<a href="/" class="inline-flex items-center gap-1.5 text-sm font-medium text-ink-secondary hover:text-ink">
					<ArrowLeft class="h-4 w-4" aria-hidden="true" />
					Back to home
				</a>
				<ModeToggle compact />
				<ThemeToggle compact />
			</div>

			<div class="mb-6">
				<h2 class="font-display text-4xl text-ink">Welcome back</h2>
				<p class="mt-1.5 text-sm text-ink-secondary">
					Sign in to your team workspace, or jump straight into a ready-to-try demo account.
				</p>
			</div>

			<!-- 1-click demo personas -->
			<div class="mb-6 space-y-2.5">
				<p class="text-xs font-medium text-ink-muted">Try instantly with one click:</p>
				<div class="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
					{#each workspace.data.personas.slice(0, 2) as persona (persona.id)}
						<button
							type="button"
							onclick={() => enterAs(persona.id)}
							class="ds-press group flex items-center gap-3 rounded-card border border-line bg-surface p-3 text-left shadow-xs hover:border-spruce hover:bg-spruce-soft/40"
						>
							<span class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-spruce-soft text-xs font-semibold text-spruce-ink">
								{persona.initials}
							</span>
							<span class="min-w-0 flex-1">
								<span class="block truncate text-sm font-semibold text-ink">{persona.name}</span>
								<span class="block truncate text-xs text-ink-muted">{persona.role}</span>
							</span>
							<ArrowRight class="ds-arrow-shift h-3.5 w-3.5 text-ink-muted group-hover:text-spruce-ink" aria-hidden="true" />
						</button>
					{/each}
				</div>
			</div>

			<div class="relative mb-6 flex items-center justify-center">
				<div class="h-px w-full bg-line"></div>
				<span class="absolute bg-canvas px-3 text-xs text-ink-muted">or sign in with email</span>
			</div>

			<div class="rounded-panel border border-line bg-surface p-6 shadow-card sm:p-7">
				{#if errorMsg}
					<div role="alert" class="mb-4 rounded-control border border-danger-border bg-danger-soft px-3.5 py-2.5 text-xs font-medium text-danger">
						{errorMsg}
					</div>
				{/if}

				<form onsubmit={handleSubmit} class="space-y-4">
					<div>
						<label for="login-email" class="mb-1.5 block text-sm font-medium text-ink">
							Work email
						</label>
						<input
							id="login-email"
							type="email"
							required
							bind:value={email}
							autocomplete="email"
							class="w-full rounded-control border border-line-strong/50 bg-surface px-3.5 py-2.5 text-sm text-ink outline-none transition-colors focus:border-spruce focus:ring-2 focus:ring-spruce/20"
							placeholder="you@company.com"
						/>
					</div>

					<div>
						<div class="mb-1.5 flex items-center justify-between">
							<label for="login-pass" class="text-sm font-medium text-ink">Password</label>
							<span class="text-xs text-ink-muted">Demo mode accepts any password</span>
						</div>
						<input
							id="login-pass"
							type="password"
							required
							bind:value={password}
							autocomplete="current-password"
							class="w-full rounded-control border border-line-strong/50 bg-surface px-3.5 py-2.5 text-sm text-ink outline-none transition-colors focus:border-spruce focus:ring-2 focus:ring-spruce/20"
						/>
					</div>

					<button
						type="submit"
						class="ds-press btn-primary flex min-h-[46px] w-full items-center justify-center gap-2 rounded-control text-sm font-semibold"
					>
						<LockKeyhole class="h-4 w-4" aria-hidden="true" />
						Sign in to Workspace
					</button>
				</form>
			</div>

			<p class="mt-6 text-center text-sm text-ink-secondary">
				New to DropSprite?
				<a href="/register" class="font-semibold text-spruce-ink hover:underline">
					Create your free account
				</a>
			</p>
		</div>
	</main>
</div>
