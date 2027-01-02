<script lang="ts">
	import '@fontsource/bricolage-grotesque/500.css';
	import '@fontsource/bricolage-grotesque/600.css';
	import '@fontsource/bricolage-grotesque/700.css';
	import '@fontsource/plus-jakarta-sans/400.css';
	import '@fontsource/plus-jakarta-sans/500.css';
	import '@fontsource/plus-jakarta-sans/600.css';
	import '@fontsource/plus-jakarta-sans/700.css';
	import '@fontsource/jetbrains-mono/400.css';
	import '@fontsource/jetbrains-mono/500.css';
	import '../app.css';
	import '../festive.css';
	import { onMount, type Snippet } from 'svelte';
	import ToastStack from '$lib/components/ToastStack.svelte';
	import FestiveOverlay from '$lib/components/FestiveOverlay.svelte';
	import { themeStore } from '$lib/stores/theme.svelte';

	let { children }: { children: Snippet } = $props();

	onMount(() => {
		themeStore.init();
	});
</script>

{@render children()}
<ToastStack />
<FestiveOverlay />
