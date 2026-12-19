import IconClock from '~icons/ph/clock';
import IconHardDrives from '~icons/ph/hard-drives';
import IconShapes from '~icons/ph/shapes';
import IconSortAscending from '~icons/ph/sort-ascending';
import IconSortDescending from '~icons/ph/sort-descending';
import IconTextAa from '~icons/ph/text-aa';
import type { SortDirectionChoice, SortFieldChoice } from '$lib/api/me';
import type { IconComponent } from './menu';

export const SORT_FIELD_OPTIONS: { value: SortFieldChoice; label: string; icon: IconComponent }[] = [
	{ value: 'name', label: 'Name', icon: IconTextAa },
	{ value: 'modified', label: 'Modified', icon: IconClock },
	{ value: 'size', label: 'Size', icon: IconHardDrives },
	{ value: 'type', label: 'Type', icon: IconShapes }
];

export const SORT_DIRECTION_OPTIONS: { value: SortDirectionChoice; label: string; icon: IconComponent }[] = [
	{ value: 'ascending', label: 'Ascending', icon: IconSortAscending },
	{ value: 'descending', label: 'Descending', icon: IconSortDescending }
];

export function sortFieldLabel(field: SortFieldChoice): string {
	return SORT_FIELD_OPTIONS.find((option) => option.value === field)?.label ?? 'Name';
}
