import type { NodeView } from '$lib/api/nodes';
import { relockNode } from '$lib/api/locks';

export type LockDialogMode = 'unlock' | 'set' | 'change' | 'remove';

type PendingLockDialog = {
	mode: LockDialogMode;
	node: Pick<NodeView, 'id' | 'name' | 'kind'>;
	resolve: (done: boolean) => void;
};

const UNLOCK_MILLISECONDS = 60 * 60 * 1000;

class LockStore {
	pending = $state<PendingLockDialog | null>(null);
	#unlockedUntil = new Map<string, number>();

	isUnlocked(nodeId: string): boolean {
		return (this.#unlockedUntil.get(nodeId) ?? 0) > Date.now();
	}

	markUnlocked(nodeId: string) {
		this.#unlockedUntil.set(nodeId, Date.now() + UNLOCK_MILLISECONDS);
	}

	forget(nodeId: string) {
		this.#unlockedUntil.delete(nodeId);
	}

	open(mode: LockDialogMode, node: PendingLockDialog['node']): Promise<boolean> {
		this.pending?.resolve(false);
		return new Promise((resolve) => {
			this.pending = { mode, node, resolve };
		});
	}

	finish(done: boolean) {
		this.pending?.resolve(done);
		this.pending = null;
	}

	async ensureUnlocked(node: Pick<NodeView, 'id' | 'name' | 'kind' | 'is_locked'>): Promise<boolean> {
		if (!node.is_locked || this.isUnlocked(node.id)) return true;
		return this.open('unlock', node);
	}

	async lockNow(nodeId: string) {
		await relockNode(nodeId);
		this.forget(nodeId);
	}
}

export const locks = new LockStore();
