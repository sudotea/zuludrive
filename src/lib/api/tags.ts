import { apiRequest } from './client';
import type { NodeView, TagView } from './nodes';
import type { ApiResponse } from './types';

export type TagSummary = ApiResponse<'TagSummary'>;

export function fetchTags(): Promise<TagSummary[]> {
	return apiRequest<TagSummary[]>('/tags');
}

export function createTag(name: string, color: string): Promise<TagView> {
	return apiRequest<TagView>('/tags', { method: 'POST', body: { name, color } });
}

export function updateTag(tagId: string, changes: { name?: string; color?: string }): Promise<TagView> {
	return apiRequest<TagView>(`/tags/${encodeURIComponent(tagId)}`, { method: 'PATCH', body: changes });
}

export function deleteTag(tagId: string): Promise<void> {
	return apiRequest<void>(`/tags/${encodeURIComponent(tagId)}`, { method: 'DELETE' });
}

export function fetchTagItems(tagId: string): Promise<NodeView[]> {
	return apiRequest<NodeView[]>(`/tags/${encodeURIComponent(tagId)}/items`);
}

export function setItemTags(nodeId: string, tagIds: string[]): Promise<void> {
	return apiRequest<void>(`/nodes/${encodeURIComponent(nodeId)}/tags`, { method: 'PUT', body: { tag_ids: tagIds } });
}

export function setFolderColor(nodeId: string, color: string | null): Promise<void> {
	return apiRequest<void>(`/nodes/${encodeURIComponent(nodeId)}/color`, { method: 'PUT', body: { color } });
}
