<script lang="ts">
	export type AppIconKey =
		| 'overview'
		| 'review'
		| 'folders'
		| 'ledger'
		| 'blocked'
		| 'automations'
		| 'activity'
		| 'settings'
		| 'verified'
		| 'alert'
		| 'shield-safe'
		| 'clock'
		| 'upload'
		| 'pdf-doc'
		| 'csv-sheet'
		| 'lock'
		| 'users'
		| 'info';

	const SIDEBAR_SET = new Set<AppIconKey>([
		'overview',
		'review',
		'folders',
		'ledger',
		'blocked',
		'automations',
		'activity',
		'settings'
	]);

	let {
		name,
		size = 24,
		class: className = ''
	}: {
		name: AppIconKey;
		size?: number;
		class?: string;
	} = $props();

	const src = $derived(
		SIDEBAR_SET.has(name)
			? `/images/icons/sidebar-${name}.webp`
			: `/images/icons/icon-${name}.webp`
	);
</script>

<img
	{src}
	alt=""
	width={size}
	height={size}
	loading="eager"
	decoding="async"
	draggable="false"
	class="shrink-0 select-none object-contain {className}"
/>
