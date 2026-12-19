export type ConfirmationOptions = {
	title: string;
	message: string;
	confirmLabel: string;
	danger?: boolean;
};

type PendingConfirmation = ConfirmationOptions & {
	resolve: (confirmed: boolean) => void;
};

class ConfirmationStore {
	pending = $state<PendingConfirmation | null>(null);

	ask(options: ConfirmationOptions): Promise<boolean> {
		this.pending?.resolve(false);
		return new Promise((resolve) => {
			this.pending = { ...options, resolve };
		});
	}

	answer(confirmed: boolean) {
		this.pending?.resolve(confirmed);
		this.pending = null;
	}
}

export const confirmations = new ConfirmationStore();
