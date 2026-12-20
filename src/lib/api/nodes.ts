import { apiRequest } from './client';
import type { ApiResponse } from './types';

export const ROOT_ID = 'root';
const CHILDREN_PAGE_SIZE = 1000;

export type NodeKind = ApiResponse<'NodeKind'>;
export type OnConflict = ApiResponse<'OnConflict'>;
export type WriteOutcome = ApiResponse<'WriteOutcome'>;

export type NodeView = ApiResponse<'NodeView'>;

export type TagView = ApiResponse<'TagView'>;

export type Breadcrumb = ApiResponse<'Breadcrumb'>;

export type GroupSpace = ApiResponse<'GroupSpace'>;

export type NodeDetails = ApiResponse<'NodeDetails'>;

export function groupRootId(groupId: string): string {
	return `group:${groupId}`;
}

export function groupFilesHref(groupId: string): string {
	return `/groups/${encodeURIComponent(groupId)}`;
}

export function groupSettingsHref(groupId: string): string {
	return `${groupFilesHref(groupId)}/settings`;
}

export function groupTrashHref(groupId: string): string {
	return `${groupFilesHref(groupId)}/trash`;
}

type ChildrenPage = {
	items: NodeView[];
	next_cursor: string | null;
};

export type WriteResponse = ApiResponse<'WriteResponse'>;

function nodePath(nodeId: string): string {
	return `/nodes/${encodeURIComponent(nodeId)}`;
}

export function folderHref(folderId: string): string {
	return folderId === ROOT_ID ? '/' : `/folder/${encodeURIComponent(folderId)}`;
}

export function downloadUrl(fileId: string): string {
	return `/api/v1/files/${encodeURIComponent(fileId)}/content`;
}

export type PreviewSize = 'small' | 'large';

export function inlineUrl(fileId: string): string {
	return `/api/v1/files/${encodeURIComponent(fileId)}/content?inline=true`;
}

export function thumbnailUrl(file: NodeView, size: PreviewSize = 'small'): string {
	if (file.preview_url) {
		return `${file.preview_url}/thumbnail/${size}?v=${file.updated_at}`;
	}
	const query = new URLSearchParams({ size, v: String(file.updated_at) });
	return `/api/v1/files/${encodeURIComponent(file.id)}/thumbnail?${query}`;
}

export function previewContentUrl(file: NodeView): string {
	return file.preview_url ? `${file.preview_url}/content` : inlineUrl(file.id);
}

export type ArchiveEntry = ApiResponse<'ArchiveEntry'>;

export type ArchiveContents = ApiResponse<'ArchiveContents'>;

export function fetchArchiveContents(fileId: string): Promise<ArchiveContents> {
	return apiRequest<ArchiveContents>(`/files/${encodeURIComponent(fileId)}/entries`);
}

export function archiveUrl(nodeIds: string[]): string {
	const query = new URLSearchParams({ ids: nodeIds.join(',') });
	return `/api/v1/archive?${query}`;
}

export function fetchNodeDetails(nodeId: string): Promise<NodeDetails> {
	return apiRequest<NodeDetails>(nodePath(nodeId));
}

export async function fetchAllChildren(folderId: string): Promise<NodeView[]> {
	const allItems: NodeView[] = [];
	let cursor: string | null = null;

	do {
		const query = new URLSearchParams({ limit: String(CHILDREN_PAGE_SIZE) });
		if (cursor) {
			query.set('cursor', cursor);
		}
		const page: ChildrenPage = await apiRequest<ChildrenPage>(`${nodePath(folderId)}/children?${query}`);
		allItems.push(...page.items);
		cursor = page.next_cursor;
	} while (cursor);

	return allItems;
}

export function createFolder(
	parentId: string,
	name: string,
	onConflict: OnConflict = 'fail'
): Promise<WriteResponse> {
	return apiRequest<WriteResponse>('/nodes', {
		method: 'POST',
		body: { parent_id: parentId, name, on_conflict: onConflict }
	});
}

export function renameNode(nodeId: string, name: string): Promise<NodeView> {
	return apiRequest<NodeView>(nodePath(nodeId), { method: 'PATCH', body: { name } });
}

export function moveNode(
	nodeId: string,
	parentId: string,
	onConflict: OnConflict = 'fail'
): Promise<NodeView> {
	return apiRequest<NodeView>(nodePath(nodeId), {
		method: 'PATCH',
		body: { parent_id: parentId, on_conflict: onConflict }
	});
}

export function copyNode(
	nodeId: string,
	parentId: string,
	onConflict: OnConflict = 'keep_both'
): Promise<WriteResponse> {
	return apiRequest<WriteResponse>(`${nodePath(nodeId)}/copy`, {
		method: 'POST',
		body: { parent_id: parentId, on_conflict: onConflict }
	});
}

export function trashNode(nodeId: string): Promise<void> {
	return apiRequest<void>(nodePath(nodeId), { method: 'DELETE' });
}

export function deleteNodePermanently(nodeId: string): Promise<void> {
	return apiRequest<void>(`${nodePath(nodeId)}?permanent=true`, { method: 'DELETE' });
}

export function restoreNode(nodeId: string): Promise<NodeView> {
	return apiRequest<NodeView>(`${nodePath(nodeId)}/restore`, { method: 'POST' });
}

export function fetchTrash(): Promise<NodeView[]> {
	return apiRequest<NodeView[]>('/trash');
}

export function fetchGroupTrash(groupId: string): Promise<NodeView[]> {
	return apiRequest<NodeView[]>(`/groups/${encodeURIComponent(groupId)}/trash`);
}

export function fetchRecent(): Promise<NodeView[]> {
	return apiRequest<NodeView[]>('/recent');
}

export type PhotoPage = {
	items: NodeView[];
	next_cursor?: string | null;
};

export type PhotoKind = 'all' | 'photos' | 'videos';

export type PhotoFilters = {
	kind: PhotoKind;
	starredOnly: boolean;
};

export function fetchPhotos(filters: PhotoFilters, cursor: string | null = null): Promise<PhotoPage> {
	const query = new URLSearchParams({ kind: filters.kind });
	if (filters.starredOnly) query.set('starred', 'true');
	if (cursor) query.set('cursor', cursor);
	return apiRequest<PhotoPage>(`/photos?${query}`);
}

export function fetchStarred(): Promise<NodeView[]> {
	return apiRequest<NodeView[]>('/starred');
}

export function fetchSharedWithMe(): Promise<NodeView[]> {
	return apiRequest<NodeView[]>('/shared');
}

export type SearchResults = ApiResponse<'SearchResults'>;

export function searchNodes(params: URLSearchParams | Record<string, string>): Promise<SearchResults> {
	return apiRequest<SearchResults>(`/search?${new URLSearchParams(params)}`);
}

export function markOpened(nodeId: string): Promise<void> {
	return apiRequest<void>(`${nodePath(nodeId)}/opened`, { method: 'POST' });
}

export function setStarred(nodeId: string, isStarred: boolean): Promise<void> {
	return apiRequest<void>(`${nodePath(nodeId)}/star`, { method: isStarred ? 'PUT' : 'DELETE' });
}

export function fetchSharedByMe(): Promise<NodeView[]> {
	return apiRequest<NodeView[]>('/shared-by-me');
}
