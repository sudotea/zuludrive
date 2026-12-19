import { fetchTags, type TagSummary } from '$lib/api/tags';

class TagStore {
	list = $state<TagSummary[]>([]);
	hasLoaded = $state(false);

	async refresh() {
		try {
			this.list = await fetchTags();
		} finally {
			this.hasLoaded = true;
		}
	}
}

export const tags = new TagStore();
