import IconArrowDown from '~icons/ph/arrow-down';
import IconArrowUp from '~icons/ph/arrow-up';
import IconCalendarCheck from '~icons/ph/calendar-check';
import IconCalendarDot from '~icons/ph/calendar-dot';
import IconCalendarMinus from '~icons/ph/calendar-minus';
import IconCalendarPlus from '~icons/ph/calendar-plus';
import IconClock from '~icons/ph/clock';
import IconEye from '~icons/ph/eye';
import IconFile from '~icons/ph/file';
import IconFileSearch from '~icons/ph/file-magnifying-glass';
import IconFolder from '~icons/ph/folder';
import IconShapes from '~icons/ph/shapes';
import IconSort from '~icons/ph/sort-ascending';
import IconTag from '~icons/ph/tag';
import IconToggle from '~icons/ph/toggle-left';
import IconUser from '~icons/ph/user';
import type { IconComponent } from './menu';
import { SEARCH_FILTERS, SORT_OPTIONS, type FilterOption } from './search-filters';

export type SearchOption = {
	key: string;
	description: string;
	icon: IconComponent;
	values: FilterOption[];
	hint?: string;
};

const filterOptions = (key: string): FilterOption[] => SEARCH_FILTERS.find((filter) => filter.key === key)?.options ?? [];

const RECENT_PRESETS: FilterOption[] = [
	{ value: 'today', label: 'Today' },
	{ value: '<7d', label: 'Last 7 days' },
	{ value: '<30d', label: 'Last 30 days' },
	{ value: 'year', label: 'This year' },
	{ value: '>1y', label: 'Older than a year' }
];

const DAY_PRESETS: FilterOption[] = [
	{ value: 'today', label: 'Today' },
	{ value: 'yesterday', label: 'Yesterday' }
];

const SIZE_PRESETS: FilterOption[] = [
	{ value: '1mb', label: '1 MB' },
	{ value: '10mb', label: '10 MB' },
	{ value: '100mb', label: '100 MB' },
	{ value: '1gb', label: '1 GB' }
];

const EXTENSION_PRESETS: FilterOption[] = ['pdf', 'docx', 'xlsx', 'pptx', 'jpg', 'png', 'mp4', 'zip'].map((value) => ({
	value,
	label: `.${value}`
}));

const DATE_HINT = 'or type a date like 2025-01-31';

export const SEARCH_OPTIONS: SearchOption[] = [
	{ key: 'doc', description: 'Text inside documents', icon: IconFileSearch, values: [], hint: 'Type words found inside files' },
	{ key: 'type', description: 'Kind of item', icon: IconShapes, values: filterOptions('type') },
	{ key: 'ext', description: 'File extension', icon: IconFile, values: EXTENSION_PRESETS, hint: 'or type any extension' },
	{ key: 'is', description: 'Item state', icon: IconToggle, values: filterOptions('is') },
	{ key: 'tag', description: 'Tagged with one of your tags', icon: IconTag, values: [] },
	{ key: 'in', description: 'Inside a folder', icon: IconFolder, values: [], hint: 'Type a folder name' },
	{ key: 'owner', description: 'Who owns the item', icon: IconUser, values: filterOptions('owner') },
	{ key: 'modified', description: 'Modified recently', icon: IconClock, values: RECENT_PRESETS },
	{ key: 'opened', description: 'Opened by you', icon: IconEye, values: filterOptions('opened') },
	{ key: 'created', description: 'Created recently', icon: IconCalendarPlus, values: RECENT_PRESETS },
	{ key: 'on', description: 'Modified on a date', icon: IconCalendarDot, values: DAY_PRESETS, hint: DATE_HINT },
	{ key: 'before', description: 'Modified before a date', icon: IconCalendarMinus, values: DAY_PRESETS, hint: DATE_HINT },
	{ key: 'after', description: 'Modified after a date', icon: IconCalendarCheck, values: DAY_PRESETS, hint: DATE_HINT },
	{ key: 'larger', description: 'Larger than a size', icon: IconArrowUp, values: SIZE_PRESETS, hint: 'or type a size like 25mb' },
	{ key: 'smaller', description: 'Smaller than a size', icon: IconArrowDown, values: SIZE_PRESETS, hint: 'or type a size like 25mb' },
	{ key: 'sort', description: 'Order of results', icon: IconSort, values: SORT_OPTIONS }
];

export function findSearchOption(key: string): SearchOption | undefined {
	const lowered = key.toLowerCase();
	return SEARCH_OPTIONS.find((option) => option.key === lowered);
}

export type SearchChip = { key: string; value: string };

const TOKEN_PATTERN = /(\w+):"([^"]*)"?|(\w+):(\S+)|("[^"]*"?|\S+)/g;

export function parseSearchText(text: string): { chips: SearchChip[]; words: string } {
	const chips: SearchChip[] = [];
	const words: string[] = [];
	for (const match of text.matchAll(TOKEN_PATTERN)) {
		const key = match[1] ?? match[3];
		const value = match[2] ?? match[4];
		if (key && value !== undefined && findSearchOption(key)) {
			chips.push({ key: key.toLowerCase(), value });
		} else {
			words.push(match[0]);
		}
	}
	return { chips, words: words.join(' ') };
}

function quoted(value: string): string {
	return /\s/.test(value) ? `"${value.replaceAll('"', '')}"` : value;
}

export function buildSearchText(chips: SearchChip[], words: string): string {
	return [...chips.map((chip) => `${chip.key}:${quoted(chip.value)}`), words.trim()].filter(Boolean).join(' ');
}
