import { apiRequest } from './client';
import type { ArchiveContents, Breadcrumb, NodeView, PreviewSize } from './nodes';
import type { ApiRequest, ApiResponse } from './types';

export type LinkType = ApiResponse<'LinkType'>;
export type UploaderNameMode = ApiResponse<'UploaderNameMode'>;
export type LinkRole = ApiResponse<'LinkRole'>;

export type ShareView = ApiResponse<'ShareView'>;

export type CreatedLink = ApiResponse<'CreatedLink'>;

export type CreateLinkInput = ApiRequest<'CreateLinkRequest'>;

export type LinkPermissions = ApiResponse<'LinkPermissions'>;

export type ShareInfo = ApiResponse<'ShareInfo'>;

export type SharedFolder = ApiResponse<'SharedFolder'>;

export const LINK_TYPE_LABELS: Record<LinkType, string> = {
	view: 'View only',
	download: 'View and download',
	upload_only: 'Upload only',
	upload_and_view: 'Upload and view'
};

export const LINK_TYPE_DESCRIPTIONS: Record<LinkType, string> = {
	view: 'People can browse and preview, but not download',
	download: 'People can browse and download',
	upload_only: 'People can upload files but cannot see the folder',
	upload_and_view: 'People can see the folder and upload into it'
};

export const LINK_ROLE_LABELS: Record<LinkRole, string> = {
	viewer: 'Viewer',
	commenter: 'Commenter',
	editor: 'Editor'
};

export const LINK_ROLE_DESCRIPTIONS: Record<LinkRole, string> = {
	viewer: 'Can open the file',
	commenter: 'Can open it in the editor to comment and suggest edits',
	editor: 'Can edit it in the editor, comment and accept suggestions'
};

function publicPath(token: string): string {
	return `/public/shares/${encodeURIComponent(token)}`;
}

export function shareUrl(token: string): string {
	return `${window.location.origin}/s/${token}`;
}

export function fetchShares(nodeId: string): Promise<ShareView[]> {
	return apiRequest<ShareView[]>(`/nodes/${encodeURIComponent(nodeId)}/shares`);
}

export function createShare(nodeId: string, input: CreateLinkInput): Promise<CreatedLink> {
	return apiRequest<CreatedLink>(`/nodes/${encodeURIComponent(nodeId)}/shares`, {
		method: 'POST',
		body: input
	});
}

export function revokeShare(shareId: string): Promise<void> {
	return apiRequest<void>(`/shares/${encodeURIComponent(shareId)}`, { method: 'DELETE' });
}

export function fetchShareInfo(token: string): Promise<ShareInfo> {
	return apiRequest<ShareInfo>(publicPath(token));
}

export function unlockShare(token: string, password: string): Promise<void> {
	return apiRequest<void>(`${publicPath(token)}/unlock`, { method: 'POST', body: { password } });
}

export function fetchSharedFolder(token: string, folderId: string): Promise<SharedFolder> {
	return apiRequest<SharedFolder>(`${publicPath(token)}/folders/${encodeURIComponent(folderId)}`);
}

export type SharedSearchResults = ApiResponse<'SharedSearchResults'>;

export function searchShared(token: string, text: string): Promise<SharedSearchResults> {
	return apiRequest<SharedSearchResults>(`${publicPath(token)}/search?${new URLSearchParams({ q: text })}`);
}

export function sharedFileUrl(token: string, fileId: string, inline = false): string {
	const query = inline ? '?inline=true' : '';
	return `/api/v1${publicPath(token)}/files/${encodeURIComponent(fileId)}/content${query}`;
}

export function sharedThumbnailUrl(token: string, file: NodeView, size: PreviewSize = 'small'): string {
	const query = new URLSearchParams({ size, v: String(file.updated_at) });
	return `/api/v1${publicPath(token)}/files/${encodeURIComponent(file.id)}/thumbnail?${query}`;
}

export function fetchSharedArchiveContents(token: string, fileId: string): Promise<ArchiveContents> {
	return apiRequest<ArchiveContents>(`${publicPath(token)}/files/${encodeURIComponent(fileId)}/entries`);
}

export function sharedArchiveUrl(token: string, nodeIds: string[]): string {
	const query = new URLSearchParams({ ids: nodeIds.join(',') });
	return `/api/v1${publicPath(token)}/archive?${query}`;
}

export type AccessLogEntry = ApiResponse<'AccessLogView'>;

export const ACCESS_ACTION_LABELS: Record<string, string> = {
	opened: 'Opened the link',
	unlock_failed: 'Wrong password',
	downloaded: 'Downloaded',
	archive_downloaded: 'Downloaded a ZIP',
	uploaded: 'Uploaded',
	commented: 'Commented'
};

export function fetchAccessLog(shareId: string): Promise<AccessLogEntry[]> {
	return apiRequest<AccessLogEntry[]>(`/shares/${encodeURIComponent(shareId)}/access-log`);
}
