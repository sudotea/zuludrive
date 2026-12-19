import type { SortDirectionChoice, SortFieldChoice } from '$lib/api/me';

const SORT_STORAGE_KEY = 'zuludrive-folder-sort';

const SORT_FIELDS: SortFieldChoice[] = ['name', 'modified', 'size', 'type'];
const SORT_DIRECTIONS: SortDirectionChoice[] = ['ascending', 'descending'];

type StoredSort = { field: SortFieldChoice; direction: SortDirectionChoice };

function readStoredSort(): StoredSort | null {
	try {
		const stored = JSON.parse(localStorage.getItem(SORT_STORAGE_KEY) ?? 'null');
		if (SORT_FIELDS.includes(stored?.field) && SORT_DIRECTIONS.includes(stored?.direction)) {
			return stored as StoredSort;
		}
		return null;
	} catch {
		return null;
	}
}

function writeStoredSort(sort: StoredSort) {
	try {
		localStorage.setItem(SORT_STORAGE_KEY, JSON.stringify(sort));
	} catch {
		return;
	}
}

const storedSort = readStoredSort();

class SortingStore {
	field = $state<SortFieldChoice>(storedSort?.field ?? 'name');
	direction = $state<SortDirectionChoice>(storedSort?.direction ?? 'ascending');
	private hasChosenSort = storedSort !== null;

	useDefaultSort(field: SortFieldChoice, direction: SortDirectionChoice) {
		if (!this.hasChosenSort) {
			this.field = field;
			this.direction = direction;
		}
	}

	setSort(field: SortFieldChoice, direction: SortDirectionChoice) {
		this.field = field;
		this.direction = direction;
		this.hasChosenSort = true;
		writeStoredSort({ field, direction });
	}

	chooseField(field: SortFieldChoice) {
		const direction = field === this.field ? this.direction : defaultDirectionFor(field);
		this.setSort(field, direction);
	}

	chooseDirection(direction: SortDirectionChoice) {
		this.setSort(this.field, direction);
	}
}

export function defaultDirectionFor(field: SortFieldChoice): SortDirectionChoice {
	return field === 'modified' || field === 'size' ? 'descending' : 'ascending';
}

export const sorting = new SortingStore();
