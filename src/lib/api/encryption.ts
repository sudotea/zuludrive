import { apiRequest } from './client';
import type { NodeView } from './nodes';
import type { WrappedFolderKey } from '$lib/encryption/crypto';

function keyPath(folderId: string): string {
	return `/encrypted-folders/${encodeURIComponent(folderId)}/key`;
}

export function createEncryptedFolder(parentId: string, name: string, key: WrappedFolderKey): Promise<NodeView> {
	return apiRequest<NodeView>('/encrypted-folders', { method: 'POST', body: { parent_id: parentId, name, ...key } });
}

export function fetchFolderKey(folderId: string): Promise<WrappedFolderKey> {
	return apiRequest<WrappedFolderKey>(keyPath(folderId));
}

export function saveFolderKey(folderId: string, previousWrappedKey: string, key: WrappedFolderKey): Promise<void> {
	return apiRequest<void>(keyPath(folderId), {
		method: 'PUT',
		body: { previous_wrapped_key: previousWrappedKey, ...key }
	});
}
