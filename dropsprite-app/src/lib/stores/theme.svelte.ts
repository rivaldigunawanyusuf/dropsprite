import type { ThemePreference } from '$lib/types';

type ViewTransitionDoc = Document & {
	startViewTransition?: (cb: () => void) => {
		finished: Promise<void>;
		updateCallbackDone: Promise<void>;
	};
};

function resolveTheme(pref: ThemePreference): 'light' | 'dark' {
	if (pref === 'system') {
		if (typeof window !== 'undefined' && window.matchMedia('(prefers-color-scheme: dark)').matches) {
			return 'dark';
		}
		return 'light';
	}
	return pref;
}

class ThemeStore {
	preference = $state<ThemePreference>('light');
	resolved = $state<'light' | 'dark'>('light');
	private initialized = false;

	init() {
		if (this.initialized || typeof window === 'undefined') return;
		this.initialized = true;
		try {
			const stored = localStorage.getItem('ds-theme') as ThemePreference | null;
			if (stored === 'light' || stored === 'dark' || stored === 'system') {
				this.preference = stored;
			}
		} catch {
			// Ignore storage errors in restricted contexts.
		}
		this.apply(false);

		const mq = window.matchMedia('(prefers-color-scheme: dark)');
		mq.addEventListener('change', () => {
			if (this.preference === 'system') this.apply(true);
		});
	}

	set(pref: ThemePreference) {
		const prevResolved = this.resolved;
		this.preference = pref;
		try {
			localStorage.setItem('ds-theme', pref);
		} catch {
			// Ignore storage errors.
		}
		const nextResolved = resolveTheme(pref);
		this.apply(nextResolved !== prevResolved);
	}

	private apply(animate: boolean) {
		this.resolved = resolveTheme(this.preference);
		if (typeof document === 'undefined') return;

		const root = document.documentElement;
		const swapDom = () => {
			root.setAttribute('data-theme-switching', '');
			root.setAttribute('data-theme', this.resolved);
			root.setAttribute('data-theme-pref', this.preference);
			// Force synchronous style resolution so every tab, button, and border paints on the exact same frame.
			void root.offsetHeight;
		};

		const clearFreeze = () => {
			requestAnimationFrame(() => {
				root.removeAttribute('data-theme-switching');
			});
		};

		const reduced =
			typeof window !== 'undefined' &&
			window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		const vtDoc = document as ViewTransitionDoc;

		if (animate && !reduced && typeof vtDoc.startViewTransition === 'function') {
			const vt = vtDoc.startViewTransition(() => {
				swapDom();
			});
			vt.finished.finally(clearFreeze);
			return;
		}

		swapDom();
		clearFreeze();
	}
}

export const themeStore = new ThemeStore();
