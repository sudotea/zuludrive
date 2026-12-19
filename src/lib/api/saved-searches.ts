import { apiRequest } from './client';
import type { ApiResponse } from './types';

export type SavedSearch = ApiResponse<'SavedSearch'>;

const SAVED_SEARCHES_PATH = '/me/saved-searches';

export function fetchSavedSearches(): Promise<SavedSearch[]> {
	return apiRequest<SavedSearch[]>(SAVED_SEARCHES_PATH);
}

export function createSavedSearch(name: string, query: string): Promise<SavedSearch> {
	return apiRequest<SavedSearch>(SAVED_SEARCHES_PATH, { method: 'POST', body: { name, query } });
}

export function renameSavedSearch(searchId: string, name: string): Promise<void> {
	return apiRequest<void>(`${SAVED_SEARCHES_PATH}/${encodeURIComponent(searchId)}`, { method: 'PATCH', body: { name } });
}

export function deleteSavedSearch(searchId: string): Promise<void> {
	return apiRequest<void>(`${SAVED_SEARCHES_PATH}/${encodeURIComponent(searchId)}`, { method: 'DELETE' });
}
