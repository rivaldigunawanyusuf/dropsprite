<script lang="ts">
	import { goto } from '$app/navigation';
	import { ArrowLeft, ArrowRight, CheckCircle2 } from '@lucide/svelte';
	import BrandMark from '$lib/components/BrandMark.svelte';
	import ModeToggle from '$lib/components/ModeToggle.svelte';
	import ThemeToggle from '$lib/components/ThemeToggle.svelte';
	import { workspace } from '$lib/stores/workspace.svelte';

	let fullName = $state('');
	let company = $state('');
	let email = $state('');
	let password = $state('');
	let errorMsg = $state('');

	function handleRegister(e: SubmitEvent) {
		e.preventDefault();
		if (fullName.trim().length < 2) {
			errorMsg = 'Please enter your name.';
			return;
		}
		if (!email.trim().includes('@')) {
			errorMsg = 'Please enter a valid work email address.';
			return;
		}
		if (password.length < 6) {
			errorMsg = 'Please choose a password with at least 6 characters.';
			return;
		}
		errorMsg = '';
		workspace.signInWithForm(fullName, email, company);
		goto('/onboarding');
	}
</script>

<div class="grid min-h-screen bg-canvas lg:grid-cols-[0.95fr_1.05fr]">
	<aside class="relative hidden flex-col overflow-hidden bg-showcase-bg p-10 text-showcase-ink lg:flex">
		<img
			src="/images/auth-3d-sculpture.webp"
			alt="Architectural 3D sculpture of cobalt glass planes, matte ceramic slabs, and a warm tangerine sphere"
			class="pointer-events-none absolute inset-x-0 bottom-0 h-[60%] w-full object-cover object-bottom"
		/>
		<div class="pointer-events-none absolute inset-0 bg-gradient-to-b from-[#070b14] via-[#070b14]/55 to-transparent"></div>

		<div class="relative z-10">
			<a href="/" class="inline-flex items-center gap-2.5 text-showcase-ink">
				<BrandMark size={32} inverted />
				<span class="font-display text-lg font-semibold">DropSprite</span>
			</a>
		</div>

		<div class="relative z-10 mt-14 max-w-md">
			<h1 class="font-display text-4xl font-semibold leading-[1.08] tracking-tight text-showcase-ink xl:text-5xl">
				Your first Smart Folder takes less than three minutes.
			</h1>
			<ul class="mt-6 space-y-3 text-sm text-[#cbd5e1]">
				<li class="flex items-center gap-2.5">
					<CheckCircle2 class="h-4 w-4 shrink-0 text-[#60a5fa]" aria-hidden="true" />
					No credit card required on Starter ($0)
				</li>
				<li class="flex items-center gap-2.5">
					<CheckCircle2 class="h-4 w-4 shrink-0 text-[#fb923c]" aria-hidden="true" />
					Plain-English toggles with zero code setup
				</li>
				<li class="flex items-center gap-2.5">
					<CheckCircle2 class="h-4 w-4 shrink-0 text-[#60a5fa]" aria-hidden="true" />
					Try with built-in sample invoices immediately
				</li>
			</ul>
		</div>

		<p class="relative z-10 mt-auto text-xs text-showcase-muted">
			Prototype notice: accounts created here stay strictly in browser memory for this session.
		</p>
	</aside>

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
				<h2 class="font-display text-4xl text-ink">Create your free account</h2>
				<p class="mt-1.5 text-sm text-ink-secondary">
					Next, we will walk you through connecting your first Smart Folder in three simple clicks.
				</p>
			</div>

			<div class="rounded-panel border border-line bg-surface p-6 shadow-card sm:p-7">
				{#if errorMsg}
					<div role="alert" class="mb-4 rounded-control border border-danger-border bg-danger-soft px-3.5 py-2.5 text-xs font-medium text-danger">
						{errorMsg}
					</div>
				{/if}

				<form onsubmit={handleRegister} class="space-y-4">
					<div>
						<label for="reg-name" class="mb-1.5 block text-sm font-medium text-ink">Full name</label>
						<input
							id="reg-name"
							type="text"
							required
							bind:value={fullName}
							placeholder="Maya Kusuma"
							autocomplete="name"
							class="w-full rounded-control border border-line-strong/50 bg-surface px-3.5 py-2.5 text-sm text-ink outline-none focus:border-spruce focus:ring-2 focus:ring-spruce/20"
						/>
					</div>

					<div>
						<label for="reg-company" class="mb-1.5 block text-sm font-medium text-ink">
							Company or team name
						</label>
						<input
							id="reg-company"
							type="text"
							bind:value={company}
							placeholder="Meridian Foods Co."
							autocomplete="organization"
							class="w-full rounded-control border border-line-strong/50 bg-surface px-3.5 py-2.5 text-sm text-ink outline-none focus:border-spruce focus:ring-2 focus:ring-spruce/20"
						/>
					</div>

					<div>
						<label for="reg-email" class="mb-1.5 block text-sm font-medium text-ink">Work email</label>
						<input
							id="reg-email"
							type="email"
							required
							bind:value={email}
							placeholder="maya@company.com"
							autocomplete="email"
							class="w-full rounded-control border border-line-strong/50 bg-surface px-3.5 py-2.5 text-sm text-ink outline-none focus:border-spruce focus:ring-2 focus:ring-spruce/20"
						/>
					</div>

					<div>
						<label for="reg-pass" class="mb-1.5 block text-sm font-medium text-ink">Password</label>
						<input
							id="reg-pass"
							type="password"
							required
							bind:value={password}
							placeholder="At least 6 characters"
							autocomplete="new-password"
							class="w-full rounded-control border border-line-strong/50 bg-surface px-3.5 py-2.5 text-sm text-ink outline-none focus:border-spruce focus:ring-2 focus:ring-spruce/20"
						/>
					</div>

					<button
						type="submit"
						class="ds-press btn-primary flex min-h-[46px] w-full items-center justify-center gap-2 rounded-control text-sm font-semibold"
					>
						Continue to Folder Setup
						<ArrowRight class="h-4 w-4" aria-hidden="true" />
					</button>
				</form>

				<button
					type="button"
					onclick={() => {
						workspace.signInAsPersona('clara');
						goto('/app');
					}}
					class="mt-3 flex min-h-[42px] w-full items-center justify-center rounded-control border border-line bg-elevated text-xs font-medium text-ink-secondary hover:bg-surface-inset hover:text-ink"
				>
					Skip setup &amp; explore live demo instead
				</button>
			</div>

			<p class="mt-6 text-center text-sm text-ink-secondary">
				Already have an account?
				<a href="/login" class="font-semibold text-spruce-ink hover:underline">Sign in</a>
			</p>
		</div>
	</main>
</div>
