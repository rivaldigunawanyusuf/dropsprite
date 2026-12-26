<script lang="ts">
	import { onMount } from 'svelte';
	import { ensureGsap } from '$lib/motion/gsap';

	let {
		forceShow = false,
		onDone
	}: {
		forceShow?: boolean;
		onDone?: () => void;
	} = $props();

	let visible = $state(false);
	let overlayEl = $state<HTMLDivElement | null>(null);
	let prismEl = $state<HTMLImageElement | null>(null);
	let wordmarkEl = $state<HTMLParagraphElement | null>(null);
	let taglineEl = $state<HTMLParagraphElement | null>(null);
	let progressEl = $state<HTMLDivElement | null>(null);
	let tl: gsap.core.Timeline | null = null;
	let leaving = false;

	function finish() {
		visible = false;
		leaving = false;
		onDone?.();
	}

	function dismiss() {
		if (!visible || leaving) return;
		leaving = true;
		tl?.kill();
		const g = ensureGsap();
		const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		if (reduced || !overlayEl) {
			finish();
			return;
		}
		g.to(overlayEl, {
			yPercent: -104,
			duration: 0.65,
			ease: 'power4.inOut',
			onComplete: finish
		});
	}

	function runIntro() {
		const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		if (reduced) {
			visible = false;
			onDone?.();
			return;
		}
		visible = true;
		leaving = false;
		requestAnimationFrame(() => {
			if (!overlayEl || !prismEl || !wordmarkEl || !taglineEl || !progressEl) return;
			const g = ensureGsap();
			g.set(overlayEl, { yPercent: 0 });
			tl = g.timeline({
				onComplete: () => dismiss()
			});
			tl.fromTo(
				prismEl,
				{
					opacity: 0.9,
					scale: 0.88,
					rotationY: -18,
					rotationX: 10,
					y: 16,
					transformPerspective: 1000
				},
				{
					opacity: 1,
					scale: 1,
					rotationY: 0,
					rotationX: 0,
					y: 0,
					duration: 0.95,
					ease: 'power3.out'
				}
			)
				.fromTo(
					wordmarkEl,
					{ opacity: 0.9, y: 12 },
					{ opacity: 1, y: 0, duration: 0.5, ease: 'power3.out' },
					'-=0.55'
				)
				.fromTo(
					taglineEl,
					{ opacity: 0.85, y: 8 },
					{ opacity: 1, y: 0, duration: 0.4, ease: 'power2.out' },
					'-=0.35'
				)
				.fromTo(
					progressEl,
					{ scaleX: 0 },
					{ scaleX: 1, duration: 1.05, ease: 'power1.inOut' },
					'-=0.4'
				)
				.to({}, { duration: 0.2 });
		});
	}

	onMount(() => {
		const params = new URLSearchParams(window.location.search);
		if (params.get('splash') === '0') {
			visible = false;
			return;
		}
		const wantsReplay = params.get('splash') === '1';
		let seen = false;
		try {
			seen = sessionStorage.getItem('ds-splash-v4-seen') === '1';
			if (!seen) sessionStorage.setItem('ds-splash-v4-seen', '1');
		} catch {
			// Ignore storage restrictions.
		}
		if (forceShow || wantsReplay || !seen) {
			runIntro();
		}

		const onKey = (e: KeyboardEvent) => {
			if (visible && (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ')) {
				dismiss();
			}
		};
		window.addEventListener('keydown', onKey);
		return () => {
			window.removeEventListener('keydown', onKey);
			tl?.kill();
		};
	});

	$effect(() => {
		if (forceShow && !visible) {
			runIntro();
		}
	});
</script>

{#if visible}
	<div
		bind:this={overlayEl}
		onclick={dismiss}
		onkeydown={(e) => {
			if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') dismiss();
		}}
		tabindex="-1"
		role="dialog"
		aria-modal="true"
		aria-label="DropSprite 3D welcome animation"
		class="fixed inset-0 z-[200] flex cursor-pointer flex-col items-center justify-center overflow-hidden bg-[#070b14] px-6 text-center text-[#f4f7fc]"
	>
		<div
			aria-hidden="true"
			class="pointer-events-none absolute inset-0"
			style="background: radial-gradient(circle at 50% 42%, rgba(29, 78, 216, 0.28) 0%, rgba(29, 78, 216, 0.06) 36%, transparent 65%), radial-gradient(circle at 58% 56%, rgba(249, 115, 22, 0.14) 0%, transparent 42%);"
		></div>

		<img
			bind:this={prismEl}
			src="/images/splash-3d-prism.webp"
			alt="Floating translucent royal cobalt glass folder prism with ceramic white layers and signal tangerine fold"
			width="1000"
			height="1000"
			style="mask-image: radial-gradient(ellipse 72% 68% at 50% 50%, #000 42%, transparent 88%); -webkit-mask-image: radial-gradient(ellipse 72% 68% at 50% 50%, #000 42%, transparent 88%);"
			class="relative z-10 h-60 w-60 object-contain mix-blend-lighten sm:h-72 sm:w-72"
		/>

		<p
			bind:this={wordmarkEl}
			class="relative z-10 mt-1 font-display text-5xl font-semibold tracking-tight text-white sm:text-6xl"
		>
			DropSprite
		</p>
		<p
			bind:this={taglineEl}
			class="relative z-10 mt-2.5 max-w-sm text-base text-[#9fb1cc]"
		>
			Smart folders that check every invoice for you.
		</p>

		<div class="relative z-10 mt-7 h-1 w-40 overflow-hidden rounded-full bg-white/15">
			<div
				bind:this={progressEl}
				class="h-full w-full origin-left rounded-full bg-gradient-to-r from-[#3b82f6] to-[#f97316]"
			></div>
		</div>

		<button
			type="button"
			onclick={(e) => {
				e.stopPropagation();
				dismiss();
			}}
			class="relative z-10 mt-8 rounded-full border border-white/20 bg-white/10 px-4 py-1.5 text-xs font-medium text-[#e2e8f0] backdrop-blur-md transition-colors hover:bg-white/20"
		>
			Skip intro
		</button>
	</div>
{/if}
