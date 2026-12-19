import { fetchStorageUsage, type StorageUsage } from '$lib/api/storage';
import type { GroupSpace } from '$lib/api/nodes';

class StorageStore {
	usage = $state<StorageUsage | null>(null);
	hasLoaded = $state(false);
	group = $state<GroupSpace | null>(null);

	async refresh() {
		try {
			this.usage = await fetchStorageUsage();
		} catch {
			this.usage = null;
		} finally {
			this.hasLoaded = true;
		}
	}

	showGroup(group: GroupSpace | null) {
		this.group = group;
	}
}

export const storage = new StorageStore();
