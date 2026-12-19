import { fetchFolderKey, saveFolderKey } from '$lib/api/encryption';
import { unwrapFolderKey, wrapFolderKey } from './crypto';

class FolderKeys {
	private keys = $state.raw<Record<string, CryptoKey>>({});

	get(rootId: string): CryptoKey | null {
		return this.keys[rootId] ?? null;
	}

	async unlock(rootId: string, password: string): Promise<boolean> {
		const wrapped = await fetchFolderKey(rootId);
		const key = await unwrapFolderKey(wrapped, password);
		if (!key) return false;
		this.keys = { ...this.keys, [rootId]: key };
		return true;
	}

	async changePassword(rootId: string, currentPassword: string, newPassword: string): Promise<boolean> {
		const wrapped = await fetchFolderKey(rootId);
		const key = await unwrapFolderKey(wrapped, currentPassword);
		if (!key) return false;
		await saveFolderKey(rootId, wrapped.wrapped_key, await wrapFolderKey(key, newPassword));
		this.keys = { ...this.keys, [rootId]: key };
		return true;
	}

	remember(rootId: string, key: CryptoKey) {
		this.keys = { ...this.keys, [rootId]: key };
	}

	lock(rootId: string) {
		const remaining = { ...this.keys };
		delete remaining[rootId];
		this.keys = remaining;
	}
}

export const folderKeys = new FolderKeys();
