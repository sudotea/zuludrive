import { ApiError, apiRequest } from './client';
import type { CommentList, CommentView, NewComment } from './comments';
import { parse, sendText } from './editing';
import type { NodeView } from './nodes';

const GUEST_NAME_KEY = 'zuludrive-guest-name';

function publicPath(token: string): string {
	return `/public/shares/${encodeURIComponent(token)}`;
}

export function readGuestName(): string {
	try {
		return localStorage.getItem(GUEST_NAME_KEY) ?? '';
	} catch {
		return '';
	}
}

export function storeGuestName(name: string) {
	try {
		localStorage.setItem(GUEST_NAME_KEY, name);
	} catch {
		return;
	}
}

export async function loadSharedText(token: string): Promise<string> {
	const response = await fetch(`/api/v1${publicPath(token)}/text`, { credentials: 'same-origin', cache: 'no-store' });
	if (!response.ok) {
		const payload = await response.json().catch(() => null);
		throw new ApiError(response.status, payload?.error?.code ?? 'load_failed', payload?.error?.message ?? 'The file could not be loaded');
	}
	return new TextDecoder('utf-8', { fatal: false }).decode(await response.arrayBuffer());
}

export function saveSharedText(token: string, guestName: string, text: string, expectedVersionId: string | null): Promise<NodeView> {
	const headers: Record<string, string> = expectedVersionId ? { 'If-Match': `"${expectedVersionId}"` } : {};
	const query = new URLSearchParams({ name: guestName });
	return sendText(`/api/v1${publicPath(token)}/text?${query}`, 'PUT', text, headers).then((response) => parse<NodeView>(response));
}

export function fetchSharedComments(token: string): Promise<CommentList> {
	return apiRequest<CommentList>(`${publicPath(token)}/comments`);
}

export function addSharedComment(token: string, guestName: string, input: NewComment): Promise<CommentView> {
	return apiRequest<CommentView>(`${publicPath(token)}/comments`, {
		method: 'POST',
		body: { ...input, guest_name: guestName }
	});
}

export function resolveSharedThread(token: string, threadId: string, resolved: boolean): Promise<void> {
	return apiRequest<void>(`${publicPath(token)}/comments/${encodeURIComponent(threadId)}/resolved`, {
		method: 'PUT',
		body: { resolved }
	});
}
