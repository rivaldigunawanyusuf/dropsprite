<script lang="ts">
	import { X } from '@lucide/svelte';
	import AppIcon from '$lib/components/AppIcon.svelte';

	let {
		open = $bindable(false),
		title,
		description,
		confirmLabel = 'Confirm',
		cancelLabel = 'Cancel',
		tone = 'primary',
		onConfirm
	}: {
		open: boolean;
		title: string;
		description: string;
		confirmLabel?: string;
		cancelLabel?: string;
		tone?: 'primary' | 'danger';
		onConfirm: () => void;
	} = $props();

	let dialogEl = $state<HTMLDialogElement | null>(null);
	let cancelBtn = $state<HTMLButtonElement | null>(null);
	const uid = $props.id();

	$effect(() => {
		const dlg = dialogEl;
		if (!dlg) return;
		if (open && !dlg.open) {
			dlg.showModal();
			queueMicrotask(() => cancelBtn?.focus());
		} else if (!open && dlg.open) {
			dlg.close();
		}
	});

	function handleCancel() {
		open = false;
	}

	function handleConfirm() {
		open = false;
		onConfirm();
	}
</script>

<dialog
	bind:this={dialogEl}
	onclose={() => (open = false)}
	onclick={(e) => {
		if (e.target === dialogEl) handleCancel();
	}}
	aria-labelledby="{uid}-title"
	aria-describedby="{uid}-desc"
	class="w-[min(92vw,440px)]"
>
	<div class="rounded-panel border border-line bg-surface p-6 shadow-float">
		<div class="flex items-start justify-between gap-4">
			<div class="flex min-w-0 items-start gap-3">
				<AppIcon name={tone === 'danger' ? 'alert' : 'verified'} size={34} class="mt-0.5" />
				<div class="min-w-0">
					<h2
						id="{uid}-title"
						class="break-words text-base font-semibold text-ink [overflow-wrap:anywhere]"
					>
						{title}
					</h2>
					<p
						id="{uid}-desc"
						class="mt-1.5 break-words text-sm leading-relaxed text-ink-secondary [overflow-wrap:anywhere]"
					>
						{description}
					</p>
				</div>
			</div>
			<button
				type="button"
				onclick={handleCancel}
				aria-label="Close dialog"
				class="shrink-0 rounded-chip p-1 text-ink-muted hover:bg-elevated hover:text-ink"
			>
				<X class="h-4 w-4" aria-hidden="true" />
			</button>
		</div>

		<div class="mt-6 flex flex-wrap justify-end gap-2.5">
			<button
				bind:this={cancelBtn}
				type="button"
				onclick={handleCancel}
				class="ds-press min-h-[42px] rounded-control border border-line-strong bg-surface px-4 text-sm font-medium text-ink hover:bg-elevated"
			>
				{cancelLabel}
			</button>
			<button
				type="button"
				onclick={handleConfirm}
				class="ds-press min-h-[42px] rounded-control px-4 text-sm font-medium {tone === 'danger'
					? 'bg-[#be123c] text-white hover:bg-[#9f1239]'
					: 'btn-primary'}"
			>
				{confirmLabel}
			</button>
		</div>
	</div>
</dialog>
