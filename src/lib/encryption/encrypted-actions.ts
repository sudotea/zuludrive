import { createFolder, downloadUrl, renameNode, type NodeView } from '$lib/api/nodes';
import type { PreviewSource } from '$lib/files/preview-sources';
import { uploads } from '$lib/stores/uploads.svelte';
import { decryptFile, encryptFile, encryptName } from './crypto';

export async function fetchDecrypted(folderKey: CryptoKey, item: NodeView): Promise<Blob> {
	const response = await fetch(downloadUrl(item.id), { credentials: 'same-origin' });
	if (!response.ok) throw new Error('The file could not be loaded');
	return decryptFile(folderKey, await response.blob(), item.mime ?? 'application/octet-stream');
}

export function saveBlob(blob: Blob, name: string) {
	const url = URL.createObjectURL(blob);
	const link = document.createElement('a');
	link.href = url;
	link.download = name;
	document.body.append(link);
	link.click();
	link.remove();
	setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

export async function uploadEncrypted(folderKey: CryptoKey, files: File[], folderId: string) {
	const encrypted: File[] = [];
	for (const file of files) {
		const [contents, name] = await Promise.all([encryptFile(folderKey, file), encryptName(folderKey, file.name)]);
		encrypted.push(new File([contents], name, { type: 'application/octet-stream', lastModified: file.lastModified }));
	}
	uploads.add(encrypted, folderId);
}

export async function createEncryptedSubfolder(folderKey: CryptoKey, parentId: string, name: string) {
	await createFolder(parentId, await encryptName(folderKey, name.trim()));
}

export async function renameEncrypted(folderKey: CryptoKey, item: NodeView, name: string) {
	await renameNode(item.id, await encryptName(folderKey, name.trim()));
}

export function decryptedPreviewSource(objectUrls: Map<string, string>): PreviewSource {
	const urlFor = (file: NodeView) => objectUrls.get(file.id) ?? '';
	return {
		contentUrl: (file) => urlFor(file),
		thumbnailUrl: (file) => urlFor(file),
		archiveContents: () => Promise.reject(new Error('Archives in encrypted folders cannot be listed')),
		canDownload: true
	};
}
