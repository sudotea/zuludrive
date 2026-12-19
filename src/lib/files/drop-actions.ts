import { errorMessage } from '$lib/api/client';
import { toasts } from '$lib/stores/toasts.svelte';
import { collectDroppedTree } from './dropped-files';
import { readDraggedNodeIds } from './drag';
import { moveItems } from './item-actions';
import { uploadTree } from './upload-tree';

export function moveNodesWithFeedback(nodeIds: string[], targetFolderId: string) {
	const movableIds = nodeIds.filter((nodeId) => nodeId !== targetFolderId);
	if (movableIds.length > 0) {
		return moveItems(movableIds, targetFolderId);
	}
}

export function uploadDroppedTransfer(dataTransfer: DataTransfer, targetFolderId: string) {
	collectDroppedTree(dataTransfer)
		.then((tree) => uploadTree(tree, targetFolderId))
		.catch((error) => {
			toasts.show(error instanceof Error ? error.message : errorMessage(error), 'error');
		});
}

export function handleFolderDrop(dataTransfer: DataTransfer, targetFolderId: string) {
	const draggedNodeIds = readDraggedNodeIds(dataTransfer);
	if (draggedNodeIds.length > 0) {
		moveNodesWithFeedback(draggedNodeIds, targetFolderId);
		return;
	}
	uploadDroppedTransfer(dataTransfer, targetFolderId);
}
