import { apiRequest } from './client';
import type { NodeView } from './nodes';
import type { ApiResponse } from './types';

export type FileVersion = ApiResponse<'VersionView'>;

function versionsPath(fileId: string): string {
	return `/files/${encodeURIComponent(fileId)}/versions`;
}

export function versionDownloadUrl(fileId: string, versionId: string): string {
	const query = new URLSearchParams({ version: versionId });
	return `/api/v1/files/${encodeURIComponent(fileId)}/content?${query}`;
}

export function fetchVersions(fileId: string): Promise<FileVersion[]> {
	return apiRequest<FileVersion[]>(versionsPath(fileId));
}

export function restoreVersion(fileId: string, versionId: string): Promise<NodeView> {
	return apiRequest<NodeView>(`${versionsPath(fileId)}/${encodeURIComponent(versionId)}/restore`, {
		method: 'POST'
	});
}

export function setKeepForever(fileId: string, versionId: string, keepForever: boolean): Promise<void> {
	return apiRequest<void>(`${versionsPath(fileId)}/${encodeURIComponent(versionId)}`, {
		method: 'PATCH',
		body: { keep_forever: keepForever }
	});
}

export function setVersionLabel(fileId: string, versionId: string, label: string): Promise<void> {
	return apiRequest<void>(`${versionsPath(fileId)}/${encodeURIComponent(versionId)}`, {
		method: 'PATCH',
		body: { label }
	});
}

export async function fetchVersionText(fileId: string, versionId: string): Promise<string> {
	const response = await fetch(versionDownloadUrl(fileId, versionId), { credentials: 'same-origin' });
	if (!response.ok) throw new Error('This version could not be loaded');
	return response.text();
}

export function deleteVersion(fileId: string, versionId: string): Promise<void> {
	return apiRequest<void>(`${versionsPath(fileId)}/${encodeURIComponent(versionId)}`, {
		method: 'DELETE'
	});
}
