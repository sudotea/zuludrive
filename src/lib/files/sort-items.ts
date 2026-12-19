import type { SortDirectionChoice, SortFieldChoice } from '$lib/api/me';
import type { NodeView } from '$lib/api/nodes';

const nameCollator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' });

function extensionOf(name: string): string {
	const dotIndex = name.lastIndexOf('.');
	return dotIndex > 0 ? name.slice(dotIndex + 1).toLowerCase() : '';
}

function compareByField(first: NodeView, second: NodeView, field: SortFieldChoice): number {
	switch (field) {
		case 'modified':
			return first.updated_at - second.updated_at;
		case 'size':
			return first.size_bytes - second.size_bytes;
		case 'type':
			return (
				nameCollator.compare(first.category, second.category) ||
				nameCollator.compare(extensionOf(first.name), extensionOf(second.name))
			);
		default:
			return 0;
	}
}

export function isHiddenName(name: string): boolean {
	return name.startsWith('.');
}

export function sortItems(items: NodeView[], field: SortFieldChoice, direction: SortDirectionChoice): NodeView[] {
	const directionFactor = direction === 'descending' ? -1 : 1;
	return [...items].sort((first, second) => {
		if (first.kind !== second.kind) {
			return first.kind === 'folder' ? -1 : 1;
		}
		const fieldResult = compareByField(first, second, field) * directionFactor;
		if (fieldResult !== 0) {
			return fieldResult;
		}
		const nameResult = nameCollator.compare(first.name, second.name);
		return field === 'name' ? nameResult * directionFactor : nameResult;
	});
}
