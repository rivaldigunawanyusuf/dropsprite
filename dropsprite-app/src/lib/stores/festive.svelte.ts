/** Festive Mode is on by default; app.html sets the attribute before first paint. */
class FestiveStore {
	on = $state(true);

	init() {
		this.on = document.documentElement.hasAttribute('data-festive');
	}

	set(next: boolean) {
		this.on = next;
		document.documentElement.toggleAttribute('data-festive', next);
		try {
			localStorage.setItem('ds-festive', next ? 'on' : 'off');
		} catch {
			// Ignore storage errors in restricted contexts.
		}
	}
}

export const festiveStore = new FestiveStore();
