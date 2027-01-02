<script lang="ts">
	import { onMount } from 'svelte';
	import { festiveStore } from '$lib/stores/festive.svelte';

	const bulbs = Array.from({ length: 28 }, (_, i) => i);
	const flakes = Array.from({ length: 16 }, (_, i) => i);

	onMount(() => festiveStore.init());
</script>

{#if festiveStore.on}
	<div class="festive-lights" aria-hidden="true">
		{#each bulbs as i (i)}<i style="--i:{i}"></i>{/each}
	</div>
	<div class="festive-snow" aria-hidden="true">
		{#each flakes as i (i)}<i style="--i:{i}">{i % 4 === 0 ? '🎅' : i % 4 === 1 ? '🧾' : '❄️'}</i>{/each}
	</div>
	<div class="festive-marquee" aria-hidden="true">
		<span>
			🎄 HO HO HO! YOUR INVOICES ARE ON THE NICE LIST 🧦 BAD PDFs GET COAL 🦌 EVERY CENT KNITTED BY
			HAND 🎁 NOW 100% ITCHIER 🧶
		</span>
	</div>
{/if}

<button type="button" class="festive-toggle" onclick={() => festiveStore.set(!festiveStore.on)}>
	{festiveStore.on ? '👔 Switch to Normal mode' : '🎄 Switch to Festive mode'}
</button>
