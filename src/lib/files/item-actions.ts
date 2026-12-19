import { goto } from '$app/navigation';
import { locks } from '$lib/stores/locks.svelte';
import { errorMessage } from '$lib/api/client';
import { uploads } from '$lib/stores/uploads.svelte';
import {
	ROOT_ID,
	archiveUrl,
	copyNode,
	downloadUrl,
	fetchNodeDetails,
	folderHref,
	groupRootId,
	moveNode,
	restoreNode,
	setStarred,
	trashNode,
	type NodeView
} from '$lib/api/nodes';
import { pluralizeItems } from '$lib/format';
import { confirmations } from '$lib/stores/confirmations.svelte';
import { notifyFolderChanged } from '$lib/stores/file-events';
import { preview } from '$lib/stores/preview.svelte';
import { ownedFilesSource, type PreviewActions } from './preview-sources';
import { preferences } from '$lib/stores/preferences.svelte';
import { storage } from '$lib/stores/storage.svelte';
import { toasts } from '$lib/stores/toasts.svelte';
import { drawingHref, isDrawing } from '$lib/drawing/scene';

function startDownload(url: string, fileName: string) {
	const link = document.createElement('a');
	link.href = url;
	link.download = fileName;
	document.body.append(link);
	link.click();
	link.remove();
}

export async function downloadItems(targets: NodeView[]) {
	if (targets.length === 0) {
		return;
	}
	for (const target of targets) {
		if (!(await locks.ensureUnlocked(target))) {
			return;
		}
	}
	const [first] = targets;
	if (targets.length === 1 && first.kind === 'file') {
		startDownload(downloadUrl(first.id), first.name);
	} else {
		startDownload(archiveUrl(targets.map((target) => target.id)), '');
	}
}

export async function openItem(item: NodeView, siblings: NodeView[] = [item], actions: PreviewActions = {}) {
	if (!(await locks.ensureUnlocked(item))) {
		return;
	}
	if (item.kind === 'folder') {
		goto(folderHref(item.id));
	} else if (isDrawing(item.name)) {
		goto(drawingHref(item.id));
	} else {
		preview.open(item, siblings, ownedFilesSource(actions));
	}
}

export function uploadNewVersion(item: NodeView) {
	const input = document.createElement('input');
	input.type = 'file';
	input.onchange = () => {
		const file = input.files?.[0];
		if (file) {
			uploads.addVersion(file, item.parent_id ?? ROOT_ID, item.name);
		}
	};
	input.click();
}

export function showItemLocation(item: NodeView) {
	goto(folderHref(item.parent_id ?? 'root'));
}

type BatchResult = {
	succeededIds: string[];
	firstError: string;
};

async function runForEach(nodeIds: string[], action: (nodeId: string) => Promise<unknown>): Promise<BatchResult> {
	const succeededIds: string[] = [];
	let firstError = '';

	for (const nodeId of nodeIds) {
		try {
			await action(nodeId);
			succeededIds.push(nodeId);
		} catch (error) {
			firstError ||= errorMessage(error);
		}
	}

	if (firstError) {
		toasts.show(firstError, 'error');
	}
	notifyFolderChanged();
	storage.refresh();
	return { succeededIds, firstError };
}

async function report(result: Promise<BatchResult>, describeSuccess: (count: number) => string, undo?: (ids: string[]) => void) {
	const { succeededIds } = await result;
	if (succeededIds.length === 0) return;
	toasts.show(describeSuccess(succeededIds.length), 'info', undo ? { label: 'Undo', run: () => undo(succeededIds) } : undefined);
}

export async function trashItems(nodeIds: string[]) {
	if (nodeIds.length === 0) {
		return;
	}
	if (preferences.current.confirm_before_trash) {
		const confirmed = await confirmations.ask({
			title: 'Move to trash',
			message: `Move ${pluralizeItems(nodeIds.length)} to the trash?`,
			confirmLabel: 'Move to trash',
			danger: true
		});
		if (!confirmed) {
			return;
		}
	}
	return report(runForEach(nodeIds, trashNode), (count) => `Moved ${pluralizeItems(count)} to trash`, undoTrash);
}

function undoTrash(nodeIds: string[]) {
	return report(runForEach(nodeIds, restoreNode), (count) => `Restored ${pluralizeItems(count)}`);
}

async function originalLocations(nodeIds: string[]): Promise<Map<string, string>> {
	const locations = new Map<string, string>();
	for (const nodeId of nodeIds) {
		try {
			const details = await fetchNodeDetails(nodeId);
			const parentId = details.node?.parent_id;
			locations.set(nodeId, parentId ?? (details.group ? groupRootId(details.group.id) : ROOT_ID));
		} catch {
			continue;
		}
	}
	return locations;
}

export async function moveItems(nodeIds: string[], targetFolderId: string) {
	const locations = await originalLocations(nodeIds);
	return report(
		runForEach(nodeIds, (nodeId) => moveNode(nodeId, targetFolderId)),
		(count) => `Moved ${pluralizeItems(count)}`,
		(movedIds) => {
			const moveBack = (nodeId: string) => {
				const originalParent = locations.get(nodeId);
				return originalParent ? moveNode(nodeId, originalParent) : Promise.reject(new Error('Original folder is unknown'));
			};
			report(runForEach(movedIds, moveBack), (count) => `Moved ${pluralizeItems(count)} back`);
		}
	);
}

export function copyItems(nodeIds: string[], targetFolderId: string) {
	return report(
		runForEach(nodeIds, (nodeId) => copyNode(nodeId, targetFolderId)),
		(count) => `Copied ${pluralizeItems(count)}`
	);
}

export function toggleStars(targets: NodeView[]) {
	const shouldStar = targets.some((target) => !target.is_starred);
	return report(
		runForEach(
			targets.map((target) => target.id),
			(nodeId) => setStarred(nodeId, shouldStar)
		),
		(count) => (shouldStar ? `Starred ${pluralizeItems(count)}` : `Removed ${pluralizeItems(count)} from Starred`)
	);
}
