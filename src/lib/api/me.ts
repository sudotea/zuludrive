import { apiRequest, getCsrfToken, ApiError } from './client';
import type { UserProfile } from './session';
import type { LinkType } from './shares';
import type { ApiRequest, ApiResponse } from './types';

export type ThemeChoice = ApiResponse<'Theme'>;
export type AccentChoice = ApiResponse<'Accent'>;
export type DensityChoice = ApiResponse<'Density'>;
export type DefaultViewChoice = ApiResponse<'DefaultView'>;
export type SortFieldChoice = ApiResponse<'SortField'>;
export type SortDirectionChoice = ApiResponse<'SortDirection'>;
export type LocaleChoice =
	ApiResponse<'Locale'>;
export type DateFormatChoice = ApiResponse<'DateFormat'>;
export type TimeFormatChoice = ApiResponse<'TimeFormat'>;
export type TimeZoneSourceChoice = ApiResponse<'TimeZoneSource'>;

export type UserPreferences = ApiResponse<'UserPreferences'>;

export type ProfileUpdate = ApiRequest<'ProfileUpdate'>;

export type SessionInfo = ApiResponse<'SessionView'>;

export type StorageDetails = ApiResponse<'StorageDetails'>;

export type MyLink = ApiResponse<'MyLinkView'>;

export const DEFAULT_PREFERENCES: UserPreferences = {
	theme: 'light',
	accent: 'indigo',
	density: 'compact',
	default_view: 'grid',
	default_sort: 'name',
	default_sort_direction: 'ascending',
	show_hidden_files: false,
	locale: 'auto',
	date_format: 'medium',
	time_format: 'auto',
	time_zone_source: 'instance',
	confirm_before_trash: false,
	email_when_shared: true,
	email_on_link_upload: false,
	trash_retention_days: null,
	show_recent_files: true
};

export function updateProfile(update: ProfileUpdate): Promise<UserProfile> {
	return apiRequest<UserProfile>('/me', { method: 'PATCH', body: update });
}

export function changePassword(currentPassword: string, newPassword: string): Promise<{ ended: number }> {
	return apiRequest<{ ended: number }>('/me/password', {
		method: 'PUT',
		body: { current_password: currentPassword, new_password: newPassword }
	});
}

export function fetchSessions(): Promise<SessionInfo[]> {
	return apiRequest<SessionInfo[]>('/me/sessions');
}

export function endSession(sessionId: string): Promise<void> {
	return apiRequest<void>(`/me/sessions/${encodeURIComponent(sessionId)}`, { method: 'DELETE' });
}

export function endOtherSessions(): Promise<{ ended: number }> {
	return apiRequest<{ ended: number }>('/me/sessions', { method: 'DELETE' });
}

export function fetchPreferences(): Promise<UserPreferences> {
	return apiRequest<UserPreferences>('/me/preferences');
}

export function savePreferences(preferences: UserPreferences): Promise<UserPreferences> {
	return apiRequest<UserPreferences>('/me/preferences', { method: 'PUT', body: preferences });
}

export function fetchStorageDetails(): Promise<StorageDetails> {
	return apiRequest<StorageDetails>('/me/storage');
}

export function fetchMyLinks(): Promise<MyLink[]> {
	return apiRequest<MyLink[]>('/me/links');
}

export function emptyTrash(): Promise<{ deleted: number }> {
	return apiRequest<{ deleted: number }>('/me/trash', { method: 'DELETE' });
}

export function removeAvatar(): Promise<void> {
	return apiRequest<void>('/me/avatar', { method: 'DELETE' });
}

export async function uploadAvatar(file: File): Promise<UserProfile> {
	const headers: Record<string, string> = { 'Content-Type': 'application/octet-stream' };
	const csrfToken = getCsrfToken();
	if (csrfToken) {
		headers['X-CSRF-Token'] = csrfToken;
	}
	const response = await fetch('/api/v1/me/avatar', { method: 'PUT', headers, body: file, credentials: 'same-origin' });
	const payload = await response.json().catch(() => null);
	if (!response.ok) {
		throw new ApiError(response.status, payload?.error?.code ?? 'unknown_error', payload?.error?.message ?? response.statusText);
	}
	return payload as UserProfile;
}
