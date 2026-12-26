<script lang="ts">
	export type SidebarIconKey =
		| 'overview'
		| 'review'
		| 'folders'
		| 'ledger'
		| 'blocked'
		| 'automations'
		| 'activity'
		| 'settings';

	let {
		name,
		active = false,
		size = 22
	}: {
		name: SidebarIconKey;
		active?: boolean;
		size?: number;
	} = $props();
</script>

<img
	src={`/images/icons/sidebar-${name}.webp`}
	alt=""
	width={size}
	height={size}
	loading="eager"
	decoding="async"
	draggable="false"
	class="shrink-0 select-none object-contain transition-transform duration-150 {active
		? 'scale-[1.06] opacity-100'
		: 'opacity-90 group-hover:scale-[1.06] group-hover:opacity-100'}"
/>
