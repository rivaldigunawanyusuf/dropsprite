<script lang="ts">
	import { X } from '@lucide/svelte';
	import AppIcon from '$lib/components/AppIcon.svelte';
	import { toastStore } from '$lib/stores/toasts.svelte';

	const toneClass = {
		success: 'border-[var(--ds-spruce-border)] bg-surface text-ink',
		warning: 'border-amber-border bg-surface text-ink',
		danger: 'border-danger-border bg-surface text-ink',
		info: 'border-line bg-surface text-ink'
	};
</script>

<div
	aria-live="polite"
	aria-atomic="false"
	class="pointer-events-none fixed bottom-4 right-4 z-[120] flex w-[min(92vw,360px)] flex-col gap-2.5"
>
	{#each toastStore.items as toast (toast.id)}
		<div
			role="status"
			class="pointer-events-auto flex items-start gap-3 overflow-hidden rounded-card border px-4 py-3 shadow-float {toneClass[
				toast.tone
			]}"
		>
			{#if toast.tone === 'success'}
				<AppIcon name="verified" size={20} class="mt-0.5" />
			{:else if toast.tone === 'warning'}
				<AppIcon name="alert" size={20} class="mt-0.5" />
			{:else if toast.tone === 'danger'}
				<AppIcon name="blocked" size={20} class="mt-0.5" />
			{:else}
				<AppIcon name="info" size={20} class="mt-0.5" />
			{/if}
			<p class="min-w-0 flex-1 break-words text-sm leading-snug text-ink [overflow-wrap:anywhere]">
				{toast.message}
			</p>
			<button
				type="button"
				onclick={() => toastStore.dismiss(toast.id)}
				aria-label="Dismiss notification"
				class="shrink-0 rounded-chip p-0.5 text-ink-muted hover:bg-elevated hover:text-ink"
			>
				<X class="h-3.5 w-3.5" aria-hidden="true" />
			</button>
		</div>
	{/each}
</div>
