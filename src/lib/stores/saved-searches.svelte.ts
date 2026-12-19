import {
	createSavedSearch,
	deleteSavedSearch,
	fetchSavedSearches,
	renameSavedSearch,
	type SavedSearch
} from '$lib/api/saved-searches';

class SavedSearchStore {
	list = $state<SavedSearch[]>([]);

	async refresh() {
		try {
			this.list = await fetchSavedSearches();
		} catch {
			this.list = [];
		}
	}

	findByQuery(query: string): SavedSearch | undefined {
		return this.list.find((search) => search.query === query);
	}

	async save(name: string, query: string) {
		await createSavedSearch(name, query);
		await this.refresh();
	}

	async rename(searchId: string, name: string) {
		await renameSavedSearch(searchId, name);
		await this.refresh();
	}

	async remove(searchId: string) {
		await deleteSavedSearch(searchId);
		this.list = this.list.filter((search) => search.id !== searchId);
	}
}

export const savedSearches = new SavedSearchStore();

export function searchQueryOf(params: URLSearchParams): string {
	const kept = new URLSearchParams(params);
	kept.delete('limit');
	kept.delete('offset');
	kept.sort();
	return kept.toString();
}
