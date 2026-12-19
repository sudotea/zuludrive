export type CategoryStyle = {
	label: string;
	textColor: string;
	barColor: string;
};

const OTHER_STYLE: CategoryStyle = { label: 'Other', textColor: 'text-ink-faint', barColor: 'bg-zinc-400 dark:bg-zinc-500' };

export const CATEGORY_STYLES: Record<string, CategoryStyle> = {
	folder: { label: 'Folders', textColor: 'text-amber-400', barColor: 'bg-amber-400' },
	image: { label: 'Images', textColor: 'text-emerald-500', barColor: 'bg-emerald-500' },
	video: { label: 'Videos', textColor: 'text-rose-500', barColor: 'bg-rose-500' },
	audio: { label: 'Audio', textColor: 'text-violet-500', barColor: 'bg-violet-500' },
	pdf: { label: 'PDFs', textColor: 'text-red-500', barColor: 'bg-red-500' },
	document: { label: 'Documents', textColor: 'text-blue-500', barColor: 'bg-blue-500' },
	spreadsheet: { label: 'Spreadsheets', textColor: 'text-green-600 dark:text-green-500', barColor: 'bg-green-600 dark:bg-green-500' },
	presentation: { label: 'Presentations', textColor: 'text-orange-500', barColor: 'bg-orange-500' },
	drawing: { label: 'Drawings', textColor: 'text-fuchsia-500', barColor: 'bg-fuchsia-500' },
	archive: { label: 'Archives', textColor: 'text-yellow-600 dark:text-yellow-500', barColor: 'bg-yellow-500' },
	code: { label: 'Code', textColor: 'text-cyan-600 dark:text-cyan-500', barColor: 'bg-cyan-500' },
	text: { label: 'Text', textColor: 'text-slate-500', barColor: 'bg-slate-500' },
	other: OTHER_STYLE
};

export function categoryStyle(category: string): CategoryStyle {
	return CATEGORY_STYLES[category] ?? OTHER_STYLE;
}

export type StoragePart = {
	key: string;
	label: string;
	bytes: number;
	barColor: string;
};

export const OLD_VERSIONS_BAR_COLOR = 'bg-ink-muted';
export const TRASH_BAR_COLOR = 'bg-ink-faint';

export function storageParts(
	categories: { category: string; bytes: number }[],
	oldVersionBytes: number,
	trashBytes: number
): StoragePart[] {
	return [
		...categories.map((usage) => {
			const style = categoryStyle(usage.category);
			return { key: usage.category, label: style.label, bytes: usage.bytes, barColor: style.barColor };
		}),
		{ key: 'old-versions', label: 'Old versions', bytes: oldVersionBytes, barColor: OLD_VERSIONS_BAR_COLOR },
		{ key: 'trash', label: 'Trash', bytes: trashBytes, barColor: TRASH_BAR_COLOR }
	].filter((part) => part.bytes > 0);
}
