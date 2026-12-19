import { apiRequest } from './client';
import type { NodeView } from './nodes';
import type { ApiResponse } from './types';

export type OfficeSession = ApiResponse<'OfficeSession'>;
export type OfficeMode = ApiResponse<'OfficeMode'>;

export const OFFICE_EXTENSIONS = ['doc', 'docx', 'odt', 'rtf', 'xls', 'xlsx', 'ods', 'csv', 'ppt', 'pptx', 'odp'];

export const SUGGESTABLE_EXTENSIONS = ['doc', 'docx', 'odt', 'rtf'];

function extensionOf(name: string): string {
	return name.includes('.') ? (name.split('.').pop()?.toLowerCase() ?? '') : '';
}

export function isOfficeFile(name: string): boolean {
	return OFFICE_EXTENSIONS.includes(extensionOf(name));
}

export function canSuggestIn(name: string): boolean {
	return SUGGESTABLE_EXTENSIONS.includes(extensionOf(name));
}

export function officeEditorHref(fileId: string, mode: OfficeMode = 'edit'): string {
	const base = `/office/${encodeURIComponent(fileId)}`;
	return mode === 'edit' ? base : `${base}?mode=${mode}`;
}

export type BlankKind = 'document' | 'spreadsheet' | 'presentation';

export function createBlankOfficeFile(parentId: string, kind: BlankKind): Promise<NodeView> {
	return apiRequest<NodeView>('/files/blank', { method: 'POST', body: { parent: parentId, kind } });
}

export function startOfficeSession(fileId: string, mode: OfficeMode = 'edit'): Promise<OfficeSession> {
	return apiRequest<OfficeSession>(`/files/${encodeURIComponent(fileId)}/office-session?mode=${mode}`, { method: 'POST' });
}
