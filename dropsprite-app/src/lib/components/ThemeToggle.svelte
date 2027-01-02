<script lang="ts">
	import { Monitor, Moon, Sun } from '@lucide/svelte';
	import { themeStore } from '$lib/stores/theme.svelte';
	import { festiveStore } from '$lib/stores/festive.svelte';
	import type { ThemePreference } from '$lib/types';

	let { compact = false }: { compact?: boolean } = $props();

	const options: { value: ThemePreference; label: string; icon: typeof Sun }[] = [
		{ value: 'light', label: 'Light', icon: Sun },
		{ value: 'dark', label: 'Dark', icon: Moon },
		{ value: 'system', label: 'System', icon: Monitor }
	];

	// Festive mode has its own colors, so picking a color theme also switches to Normal mode.
	function choose(value: ThemePreference) {
		if (festiveStore.on) festiveStore.set(false);
		themeStore.set(value);
	}
</script>

<div
	class="inline-flex items-center rounded-control border border-line bg-elevated p-0.5"
	role="group"
	aria-label="Color theme"
>
	{#each options as opt (opt.value)}
		{const Icon = $derived(opt.icon)}
		{const active = $derived(!festiveStore.on && themeStore.preference === opt.value)}
		<button
			type="button"
			onclick={() => choose(opt.value)}
			aria-label={`${opt.label} theme`}
			aria-pressed={active}
			title={`${opt.label} theme`}
			class="ds-press inline-flex items-center justify-center gap-1.5 rounded-[7px] px-2 py-1.5 text-xs font-medium {active
				? 'bg-surface text-ink shadow-xs'
				: 'text-ink-muted hover:text-ink'}"
		>
			<Icon class="h-3.5 w-3.5" aria-hidden="true" />
			{#if !compact}
				<span class="hidden sm:inline">{opt.label}</span>
			{/if}
		</button>
	{/each}
</div>
