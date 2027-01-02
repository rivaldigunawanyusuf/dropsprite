<script lang="ts">
	import { festiveStore } from '$lib/stores/festive.svelte';

	let { compact = false }: { compact?: boolean } = $props();

	const options = [
		{ festive: false, label: 'Normal', icon: '👔' },
		{ festive: true, label: 'Festive', icon: '🎄' }
	];
</script>

<div
	class="inline-flex shrink-0 items-center rounded-control border border-line bg-elevated p-0.5"
	role="group"
	aria-label="Display mode"
>
	{#each options as opt (opt.label)}
		<button
			type="button"
			onclick={() => festiveStore.set(opt.festive)}
			aria-label={`${opt.label} mode`}
			aria-pressed={festiveStore.on === opt.festive}
			title={`${opt.label} mode`}
			class="ds-press inline-flex items-center justify-center gap-1.5 whitespace-nowrap rounded-[7px] px-2 py-1.5 text-xs font-medium {festiveStore.on ===
			opt.festive
				? 'bg-surface text-ink shadow-xs'
				: 'text-ink-muted hover:text-ink'}"
		>
			<span aria-hidden="true">{opt.icon}</span>
			<span class={compact ? 'hidden xl:inline' : ''}>{opt.label}</span>
		</button>
	{/each}
</div>
