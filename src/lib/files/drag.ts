const NODE_DRAG_TYPE = 'application/x-zuludrive-nodes';
const FILES_DRAG_TYPE = 'Files';

export function isNodeDrag(event: DragEvent): boolean {
	return event.dataTransfer?.types.includes(NODE_DRAG_TYPE) ?? false;
}

export function isFileDrag(event: DragEvent): boolean {
	return event.dataTransfer?.types.includes(FILES_DRAG_TYPE) ?? false;
}

export function isDroppable(event: DragEvent): boolean {
	return isNodeDrag(event) || isFileDrag(event);
}

export function writeDraggedNodeIds(dataTransfer: DataTransfer, nodeIds: string[]) {
	dataTransfer.setData(NODE_DRAG_TYPE, JSON.stringify(nodeIds));
	dataTransfer.effectAllowed = 'move';
}

export function readDraggedNodeIds(dataTransfer: DataTransfer): string[] {
	const rawValue = dataTransfer.getData(NODE_DRAG_TYPE);
	if (!rawValue) {
		return [];
	}
	try {
		const parsed: unknown = JSON.parse(rawValue);
		return Array.isArray(parsed) ? parsed.filter((value) => typeof value === 'string') : [];
	} catch {
		return [];
	}
}
