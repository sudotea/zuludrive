import { apiRequest } from './client';
import type { ApiResponse } from './types';

export type CommentView = ApiResponse<'CommentView'>;
export type CommentThread = ApiResponse<'CommentThread'>;
export type CommentList = ApiResponse<'CommentList'>;
export type CommentAnchor = ApiResponse<'CommentAnchor'>;

export type NewComment = {
	body: string;
	thread_id?: string | null;
	anchor?: CommentAnchor | null;
	suggestion?: string | null;
};

export function fetchComments(nodeId: string): Promise<CommentList> {
	return apiRequest<CommentList>(`/nodes/${encodeURIComponent(nodeId)}/comments`);
}

export function addComment(nodeId: string, body: string, threadId?: string): Promise<CommentView> {
	return apiRequest<CommentView>(`/nodes/${encodeURIComponent(nodeId)}/comments`, {
		method: 'POST',
		body: { body, thread_id: threadId ?? null }
	});
}

export function postComment(nodeId: string, input: NewComment): Promise<CommentView> {
	return apiRequest<CommentView>(`/nodes/${encodeURIComponent(nodeId)}/comments`, { method: 'POST', body: input });
}

export function editComment(commentId: string, body: string): Promise<void> {
	return apiRequest<void>(`/comments/${encodeURIComponent(commentId)}`, { method: 'PATCH', body: { body } });
}

export function deleteComment(commentId: string): Promise<void> {
	return apiRequest<void>(`/comments/${encodeURIComponent(commentId)}`, { method: 'DELETE' });
}

export function resolveThread(threadId: string, resolved: boolean): Promise<void> {
	return apiRequest<void>(`/comments/${encodeURIComponent(threadId)}/resolved`, { method: 'PUT', body: { resolved } });
}
