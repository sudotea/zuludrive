export type FilterOption = { value: string; label: string };

export type FilterDefinition = {
	key: string;
	label: string;
	options: FilterOption[];
};

export const SEARCH_FILTERS: FilterDefinition[] = [
	{
		key: 'type',
		label: 'Type',
		options: [
			{ value: 'folder', label: 'Folders' },
			{ value: 'document', label: 'Documents' },
			{ value: 'spreadsheet', label: 'Spreadsheets' },
			{ value: 'presentation', label: 'Presentations' },
			{ value: 'drawing', label: 'Drawings' },
			{ value: 'pdf', label: 'PDFs' },
			{ value: 'image', label: 'Images' },
			{ value: 'video', label: 'Videos' },
			{ value: 'audio', label: 'Audio' },
			{ value: 'archive', label: 'Archives' },
			{ value: 'code', label: 'Code' },
			{ value: 'text', label: 'Text' }
		]
	},
	{
		key: 'modified',
		label: 'Modified',
		options: [
			{ value: 'today', label: 'Today' },
			{ value: '<7d', label: 'Last 7 days' },
			{ value: '<30d', label: 'Last 30 days' },
			{ value: 'year', label: 'This year' },
			{ value: '>1y', label: 'Older than a year' }
		]
	},
	{
		key: 'opened',
		label: 'Opened',
		options: [
			{ value: 'today', label: 'Today' },
			{ value: '<7d', label: 'Last 7 days' },
			{ value: '<30d', label: 'Last 30 days' },
			{ value: 'year', label: 'This year' }
		]
	},
	{
		key: 'size',
		label: 'Size',
		options: [
			{ value: 'lt1mb', label: 'Under 1 MB' },
			{ value: '1mb-100mb', label: '1 to 100 MB' },
			{ value: '100mb-1gb', label: '100 MB to 1 GB' },
			{ value: 'gt1gb', label: 'Over 1 GB' }
		]
	},
	{
		key: 'owner',
		label: 'Owner',
		options: [
			{ value: 'me', label: 'Owned by me' },
			{ value: 'anyone', label: 'Anyone (includes shared)' }
		]
	},
	{
		key: 'is',
		label: 'More',
		options: [
			{ value: 'starred', label: 'Starred' },
			{ value: 'shared', label: 'Shared' },
			{ value: 'versions', label: 'Has old versions' },
			{ value: 'trashed', label: 'In the trash' }
		]
	}
];

export const SORT_OPTIONS: FilterOption[] = [
	{ value: 'relevance', label: 'Best match' },
	{ value: 'name', label: 'Name' },
	{ value: 'modified', label: 'Modified' },
	{ value: 'created', label: 'Created' },
	{ value: 'size', label: 'Size' },
	{ value: 'type', label: 'Type' }
];

export const SEARCH_SYNTAX_HINTS: { example: string; meaning: string }[] = [
	{ example: 'doc:invoice', meaning: 'Words inside documents only' },
	{ example: 'type:pdf', meaning: 'Only PDFs (also image, video, document, folder...)' },
	{ example: 'larger:10mb', meaning: 'Bigger than a size (also smaller:)' },
	{ example: 'before:2025-01-31', meaning: 'Modified before a date (also after:, on:)' },
	{ example: 'ext:png', meaning: 'By file extension' },
	{ example: 'size:>10mb', meaning: 'Bigger than 10 MB (also <, 1mb-5mb)' },
	{ example: 'modified:<7d', meaning: 'Changed in the last 7 days (also >30d, 2025-01-31)' },
	{ example: 'opened:<7d', meaning: 'Files you opened in the last 7 days' },
	{ example: 'in:"Work"', meaning: 'Inside a folder and its subfolders' },
	{ example: 'is:starred', meaning: 'Starred (also shared, trashed, versions)' },
	{ example: 'tag:tax', meaning: 'With one of your tags' },
	{ example: '"exact words"', meaning: 'Words together, filters inside quotes are plain text' },
	{ example: '-draft', meaning: 'Leave out names containing draft' }
];

const RECENT_SEARCHES_KEY = 'zuludrive-recent-searches';
const MAX_RECENT_SEARCHES = 8;

export function readRecentSearches(): string[] {
	try {
		const stored = JSON.parse(localStorage.getItem(RECENT_SEARCHES_KEY) ?? '[]');
		return Array.isArray(stored) ? stored.filter((entry): entry is string => typeof entry === 'string') : [];
	} catch {
		return [];
	}
}

export function rememberSearch(query: string) {
	const trimmed = query.trim();
	if (!trimmed) return;
	const updated = [trimmed, ...readRecentSearches().filter((entry) => entry !== trimmed)].slice(0, MAX_RECENT_SEARCHES);
	try {
		localStorage.setItem(RECENT_SEARCHES_KEY, JSON.stringify(updated));
	} catch {
		return;
	}
}

export function forgetRecentSearches() {
	try {
		localStorage.removeItem(RECENT_SEARCHES_KEY);
	} catch {
		return;
	}
}
