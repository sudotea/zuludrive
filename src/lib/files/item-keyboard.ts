import type { NodeView } from '$lib/api/nodes';
import { preview } from '$lib/stores/preview.svelte';
import type { Selection } from './selection.svelte';

type KeyboardOptions = {
	items: NodeView[];
	selection: Selection;
	canEdit: boolean;
	onopen: (item: NodeView) => void;
	onrename: (item: NodeView) => void;
	ontrash: () => void;
};

export function handleItemKeydown(event: KeyboardEvent, options: KeyboardOptions) {
	if (preview.current) {
		return;
	}
	const { items, selection, canEdit } = options;
	const orderedIds = items.map((item) => item.id);
	const selectedItems = items.filter((item) => selection.has(item.id));
	const singleItem = selectedItems.length === 1 ? selectedItems[0] : null;

	if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'a') {
		event.preventDefault();
		selection.selectAll(orderedIds);
		return;
	}

	switch (event.key) {
		case 'ArrowDown':
		case 'ArrowRight':
			event.preventDefault();
			selection.moveBy(1, orderedIds, event.shiftKey);
			break;
		case 'ArrowUp':
		case 'ArrowLeft':
			event.preventDefault();
			selection.moveBy(-1, orderedIds, event.shiftKey);
			break;
		case 'Enter':
			if (singleItem) {
				options.onopen(singleItem);
			}
			break;
		case 'Delete':
			if (selection.size > 0 && canEdit) {
				options.ontrash();
			}
			break;
		case 'F2':
			if (singleItem && canEdit) {
				options.onrename(singleItem);
			}
			break;
		case 'Escape':
			selection.clear();
			break;
	}
}
