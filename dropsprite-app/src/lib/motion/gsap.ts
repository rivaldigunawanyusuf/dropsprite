import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';

let registered = false;

export function ensureGsap() {
	if (typeof window !== 'undefined' && !registered) {
		gsap.registerPlugin(ScrollTrigger);
		registered = true;
	}
	return gsap;
}

/**
 * Sets up a scoped GSAP context wrapped in matchMedia so spatial motion
 * automatically respects prefers-reduced-motion and cleans up on unmount.
 */
export function setupMotion(
	scope: HTMLElement | null,
	animatedSetup: () => void,
	reducedSetup?: () => void
): () => void {
	if (!scope || typeof window === 'undefined') return () => {};
	ensureGsap();
	const mm = gsap.matchMedia();

	mm.add(
		{
			motion: '(prefers-reduced-motion: no-preference)',
			reduce: '(prefers-reduced-motion: reduce)'
		},
		(ctx) => {
			const scopeCtx = gsap.context(() => {
				if (ctx.conditions?.reduce) {
					reducedSetup?.();
				} else {
					animatedSetup();
				}
			}, scope);
			return () => scopeCtx.revert();
		}
	);

	return () => mm.revert();
}

export function revealBelowFold(scope: HTMLElement) {
	const g = ensureGsap();
	const els = scope.querySelectorAll<HTMLElement>('[data-reveal]');
	els.forEach((el) => {
		const rect = el.getBoundingClientRect();
		// Never hide above-the-fold or initially intersecting elements.
		if (rect.top < window.innerHeight * 0.92 && rect.bottom > 0) {
			g.set(el, { opacity: 1, y: 0 });
			return;
		}
		g.fromTo(
			el,
			{ opacity: 0, y: 16 },
			{
				opacity: 1,
				y: 0,
				duration: 0.5,
				ease: 'power3.out',
				clearProps: 'transform',
				scrollTrigger: {
					trigger: el,
					start: 'top 90%',
					once: true
				}
			}
		);
	});
}
