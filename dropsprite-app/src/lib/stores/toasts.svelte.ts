export type ToastTone = 'success' | 'warning' | 'danger' | 'info';

export interface ToastItem {
	id: number;
	message: string;
	tone: ToastTone;
}

class ToastStore {
	items = $state<ToastItem[]>([]);
	private seq = 1;

	show(message: string, tone: ToastTone = 'info', durationMs = 4200) {
		const id = this.seq++;
		this.items = [...this.items.slice(-3), { id, message, tone }];
		if (typeof window !== 'undefined') {
			window.setTimeout(() => this.dismiss(id), durationMs);
		}
	}

	dismiss(id: number) {
		this.items = this.items.filter((t) => t.id !== id);
	}
}

export const toastStore = new ToastStore();
