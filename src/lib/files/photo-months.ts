import type { NodeView } from '$lib/api/nodes';
import { region } from '$lib/stores/region.svelte';

export type PhotoMonth = {
	key: string;
	label: string;
	photos: NodeView[];
};

export function groupByMonth(photos: NodeView[]): PhotoMonth[] {
	const formatter = new Intl.DateTimeFormat(region.languageTag, { month: 'long', year: 'numeric' });
	const months: PhotoMonth[] = [];
	for (const photo of photos) {
		const date = new Date(photo.created_at * 1000);
		const key = `${date.getFullYear()}-${date.getMonth()}`;
		const current = months.at(-1);
		if (current?.key === key) {
			current.photos.push(photo);
		} else {
			months.push({ key, label: formatter.format(date), photos: [photo] });
		}
	}
	return months;
}
