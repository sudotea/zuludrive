import { createFolder } from '$lib/api/nodes';
import { notifyFolderChanged } from '$lib/stores/file-events';
import { uploads } from '$lib/stores/uploads.svelte';
import { hasNestedPaths, type DroppedTree } from './dropped-files';

const ROOT_PATH = '';

function parentPathOf(path: string): string {
	const separatorIndex = path.lastIndexOf('/');
	return separatorIndex === -1 ? ROOT_PATH : path.slice(0, separatorIndex);
}

function baseNameOf(path: string): string {
	return path.slice(path.lastIndexOf('/') + 1);
}

function allDirectoryPaths(tree: DroppedTree): string[] {
	const directories = new Set(tree.directories);

	for (const { relativePath } of tree.files) {
		let parentPath = parentPathOf(relativePath);
		while (parentPath !== ROOT_PATH) {
			directories.add(parentPath);
			parentPath = parentPathOf(parentPath);
		}
	}

	return [...directories].sort((left, right) => left.split('/').length - right.split('/').length);
}

async function createFolders(directoryPaths: string[], rootFolderId: string): Promise<Map<string, string>> {
	const folderIds = new Map<string, string>([[ROOT_PATH, rootFolderId]]);

	for (const directoryPath of directoryPaths) {
		const parentFolderId = folderIds.get(parentPathOf(directoryPath));
		if (!parentFolderId) {
			continue;
		}

		const folderName = baseNameOf(directoryPath);
		const response = await createFolder(parentFolderId, folderName, 'skip');
		if (response.node.kind !== 'folder') {
			throw new Error(`"${folderName}" already exists and is not a folder`);
		}
		folderIds.set(directoryPath, response.node.id);
	}

	return folderIds;
}

export async function uploadTree(tree: DroppedTree, targetFolderId: string): Promise<void> {
	if (!hasNestedPaths(tree)) {
		uploads.add(
			tree.files.map((item) => item.file),
			targetFolderId
		);
		return;
	}

	const folderIds = await createFolders(allDirectoryPaths(tree), targetFolderId);
	notifyFolderChanged(targetFolderId);

	const filesByFolder = new Map<string, File[]>();
	for (const { file, relativePath } of tree.files) {
		const folderId = folderIds.get(parentPathOf(relativePath));
		if (!folderId) {
			continue;
		}
		const folderFiles = filesByFolder.get(folderId) ?? [];
		folderFiles.push(file);
		filesByFolder.set(folderId, folderFiles);
	}

	for (const [folderId, files] of filesByFolder) {
		uploads.add(files, folderId);
	}
}
