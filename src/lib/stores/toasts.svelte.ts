const TOAST_DURATION_MS = 5000;
const TOAST_WITH_ACTION_DURATION_MS = 10000;

export type ToastKind = 'info' | 'error';

export type ToastAction = {
	label: string;
	run: () => void;
};

export type Toast = {
	id: number;
	message: string;
	kind: ToastKind;
	action?: ToastAction;
};

class ToastStore {
	items = $state<Toast[]>([]);
	private nextId = 1;

	show(message: string, kind: ToastKind = 'info', action?: ToastAction) {
		const id = this.nextId++;
		this.items.push({ id, message, kind, action });
		setTimeout(() => this.dismiss(id), action ? TOAST_WITH_ACTION_DURATION_MS : TOAST_DURATION_MS);
	}

	runAction(toast: Toast) {
		this.dismiss(toast.id);
		toast.action?.run();
	}

	dismiss(id: number) {
		this.items = this.items.filter((toast) => toast.id !== id);
	}
}

export const toasts = new ToastStore();
