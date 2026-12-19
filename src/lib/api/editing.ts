import { ApiError, getCsrfToken } from './client';
import type { NodeView } from './nodes';

const API_BASE = '/api/v1';

export async function sendText(url: string, method: 'PUT', text: string, extraHeaders: Record<string, string> = {}): Promise<Response> {
	const headers: Record<string, string> = { 'Content-Type': 'text/plain; charset=utf-8', ...extraHeaders };
	const csrfToken = getCsrfToken();
	if (csrfToken) headers['X-CSRF-Token'] = csrfToken;
	return fetch(url, { method, headers, body: text, credentials: 'same-origin' });
}

export async function parse<T>(response: Response): Promise<T> {
	const payload = await response.json().catch(() => null);
	if (!response.ok) {
		throw new ApiError(response.status, payload?.error?.code ?? 'unknown_error', payload?.error?.message ?? response.statusText);
	}
	return payload as T;
}

export function saveFileText(fileId: string, text: string, expectedVersionId: string | null): Promise<NodeView> {
	const headers: Record<string, string> = expectedVersionId ? { 'If-Match': `"${expectedVersionId}"` } : {};
	return sendText(`${API_BASE}/files/${encodeURIComponent(fileId)}/content`, 'PUT', text, headers).then((response) =>
		parse<NodeView>(response)
	);
}

export async function createTextFile(parentId: string, name: string, text = ''): Promise<NodeView> {
	const query = new URLSearchParams({ parent: parentId, name, on_conflict: 'keep_both' });
	const response = await sendText(`${API_BASE}/files?${query}`, 'PUT', text);
	const result = await parse<{ node: NodeView }>(response);
	return result.node;
}

export async function loadFileText(fileId: string): Promise<string> {
	const response = await fetch(`${API_BASE}/files/${encodeURIComponent(fileId)}/content`, { credentials: 'same-origin' });
	if (!response.ok) throw new ApiError(response.status, 'load_failed', 'The file could not be loaded');
	return new TextDecoder('utf-8', { fatal: false }).decode(await response.arrayBuffer());
}
