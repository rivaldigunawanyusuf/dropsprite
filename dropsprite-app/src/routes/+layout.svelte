<script lang="ts">
	import '../app.css';
	import { onMount, type Snippet } from 'svelte';
	import ToastStack from '$lib/components/ToastStack.svelte';
	import { themeStore } from '$lib/stores/theme.svelte';

	let { children }: { children: Snippet } = $props();

	onMount(() => {
		themeStore.init();
	});
</script>

{@render children()}
<ToastStack />
