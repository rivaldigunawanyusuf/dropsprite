<script lang="ts">
	import { X } from '@lucide/svelte';
	import { formatUsd } from '$lib/format';
	import { workspace } from '$lib/stores/workspace.svelte';
	import type { InvoiceRecord } from '$lib/types';

	let {
		open = $bindable(false),
		invoice = null,
		onSaved
	}: {
		open: boolean;
		invoice: InvoiceRecord | null;
		onSaved?: (recordId: string) => void;
	} = $props();

	let dialogEl = $state<HTMLDialogElement | null>(null);

	let invoiceNumber = $state('');
	let vendor = $state('');
	let vendorEmail = $state('');
	let fileName = $state('');
	let folderId = $state('');
	let dueDate = $state('Jan 30, 2027');
	let subtotal = $state(0);
	let tax = $state(0);
	let ibanLast4 = $state('');

	const computedTotal = $derived(
		Math.max(0, Math.round(((Number(subtotal) || 0) + (Number(tax) || 0)) * 100) / 100)
	);

	$effect(() => {
		const dlg = dialogEl;
		if (!dlg) return;
		if (open && invoice && invoice.status === 'needs_review') {
			invoiceNumber = invoice.invoiceNumber;
			vendor = invoice.vendor;
			vendorEmail = invoice.vendorEmail;
			fileName = invoice.fileName;
			folderId = invoice.folderId;
			dueDate = invoice.dueDate;
			subtotal = invoice.subtotal;
			tax = invoice.tax;
			ibanLast4 = invoice.ibanLast4;
			if (!dlg.open) dlg.showModal();
		} else if (dlg.open) {
			dlg.close();
		}
	});

	function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		if (!invoice || !vendor.trim()) return;
		workspace.updateInvoice(invoice.id, {
			invoiceNumber,
			vendor,
			vendorEmail,
			fileName,
			folderId,
			dueDate,
			subtotal,
			tax,
			ibanLast4
		});
		open = false;
		onSaved?.(invoice.id);
	}
</script>

<dialog
	bind:this={dialogEl}
	onclose={() => (open = false)}
	onclick={(e) => {
		if (e.target === dialogEl) open = false;
	}}
	aria-labelledby="invoice-editor-title"
	class="w-[min(94vw,560px)]"
>
	<div class="max-h-[90dvh] overflow-y-auto rounded-panel border border-line bg-surface p-6 shadow-float">
		<div class="flex items-start justify-between gap-4">
			<div>
				<h2 id="invoice-editor-title" class="text-lg font-semibold text-ink">
					Correct {invoice?.invoiceNumber ?? 'pending invoice'}
				</h2>
				<p class="mt-0.5 text-xs text-ink-muted">
					Edits are recorded in the Activity Log. Saving does not approve this invoice.
				</p>
			</div>
			<button
				type="button"
				onclick={() => (open = false)}
				aria-label="Close invoice dialog"
				class="shrink-0 rounded-chip p-1 text-ink-muted hover:bg-elevated hover:text-ink"
			>
				<X class="h-4 w-4" aria-hidden="true" />
			</button>
		</div>

		<form onsubmit={handleSubmit} class="mt-5 space-y-4">
			<div class="grid grid-cols-1 gap-3.5 sm:grid-cols-2">
				<div>
					<label for="ie-vendor" class="mb-1 block text-xs font-medium text-ink">Vendor name</label>
					<input
						id="ie-vendor"
						type="text"
						required
						bind:value={vendor}
						placeholder="Pacific Supply Co."
						class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-brand"
					/>
				</div>
				<div>
					<label for="ie-num" class="mb-1 block text-xs font-medium text-ink">Invoice number</label>
					<input
						id="ie-num"
						type="text"
						bind:value={invoiceNumber}
						placeholder="INV-2026-0450"
						class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 font-mono text-sm text-ink outline-none focus:border-brand"
					/>
				</div>
				<div>
					<label for="ie-email" class="mb-1 block text-xs font-medium text-ink">Vendor email</label>
					<input
						id="ie-email"
						type="email"
						bind:value={vendorEmail}
						placeholder="billing@vendor.example"
						class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-brand"
					/>
				</div>
				<div>
					<label for="ie-file" class="mb-1 block text-xs font-medium text-ink">File name</label>
					<input
						id="ie-file"
						type="text"
						bind:value={fileName}
						placeholder="Vendor_INV-0450.pdf"
						class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-brand"
					/>
				</div>
				<div>
					<label for="ie-folder" class="mb-1 block text-xs font-medium text-ink">Smart Folder</label>
					<select
						id="ie-folder"
						bind:value={folderId}
						class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-brand"
					>
						{#each workspace.data.folders as f (f.id)}
							<option value={f.id}>{f.name}</option>
						{/each}
					</select>
				</div>
				<div>
					<label for="ie-due" class="mb-1 block text-xs font-medium text-ink">Due date</label>
					<input
						id="ie-due"
						type="text"
						bind:value={dueDate}
						placeholder="Jan 30, 2027"
						class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 text-sm text-ink outline-none focus:border-brand"
					/>
				</div>
				<div>
					<label for="ie-iban" class="mb-1 block text-xs font-medium text-ink">Bank last 4 digits</label>
					<input
						id="ie-iban"
						type="text"
						maxlength="4"
						bind:value={ibanLast4}
						placeholder="4022"
						class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 font-mono text-sm text-ink outline-none focus:border-brand"
					/>
				</div>
				<div>
					<label for="ie-sub" class="mb-1 block text-xs font-medium text-ink">Subtotal (USD)</label>
					<input
						id="ie-sub"
						type="number"
						min="0"
						step="0.01"
						bind:value={subtotal}
						class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 font-mono text-sm tabular-nums text-ink outline-none focus:border-brand"
					/>
				</div>
				<div class="sm:col-span-2">
					<label for="ie-tax" class="mb-1 block text-xs font-medium text-ink">Tax (USD)</label>
					<input
						id="ie-tax"
						type="number"
						min="0"
						step="0.01"
						bind:value={tax}
						class="w-full rounded-control border border-line-strong/40 bg-surface px-3 py-2 font-mono text-sm tabular-nums text-ink outline-none focus:border-brand"
					/>
				</div>
			</div>

			<div class="flex items-center justify-between rounded-control bg-elevated/80 px-4 py-2.5 text-sm">
				<span class="font-medium text-ink-secondary">Calculated total</span>
				<span class="font-mono text-base font-semibold tabular-nums text-ink">
					{formatUsd(computedTotal)}
				</span>
			</div>

			<div class="flex justify-end gap-2.5 pt-2">
				<button
					type="button"
					onclick={() => (open = false)}
					class="min-h-[42px] rounded-control border border-line-strong/40 bg-surface px-4 text-sm font-medium text-ink hover:bg-elevated"
				>
					Cancel
				</button>
				<button
					type="submit"
					class="btn-primary min-h-[42px] rounded-control px-5 text-sm font-semibold"
				>
					Save corrections
				</button>
			</div>
		</form>
	</div>
</dialog>
