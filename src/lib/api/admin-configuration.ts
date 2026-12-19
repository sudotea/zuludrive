import { ApiError, apiRequest, getCsrfToken } from './client';
import type { BrandingAsset } from './site';
import type { ApiRequest, ApiResponse } from './types';

export type StorageKind = ApiResponse<'StorageKind'>;

export type S3Settings = ApiResponse<'S3SettingsView'>;

export type StorageSettings = ApiResponse<'StorageSettingsView'>;

export type StorageSettingsInput = ApiRequest<'StorageSettingsInput'>;

export type EncryptionStatus = ApiResponse<'EncryptionStatus'>;

export type ProviderSource = ApiResponse<'ProviderSource'>;

export type SignInProviderView = ApiResponse<'ProviderView'>;

export type SignInProviderList = ApiResponse<'ProviderList'>;

export type SignInProviderInput = ApiRequest<'ProviderInput'>;

export function fetchStorageSettings(): Promise<StorageSettings> {
	return apiRequest<StorageSettings>('/admin/storage');
}

export function testStorageSettings(input: StorageSettingsInput): Promise<{ ok: boolean }> {
	return apiRequest<{ ok: boolean }>('/admin/storage/test', { method: 'POST', body: input });
}

export function saveStorageSettings(input: StorageSettingsInput): Promise<StorageSettings> {
	return apiRequest<StorageSettings>('/admin/storage', { method: 'PUT', body: input });
}

export function resetStorageSettings(): Promise<StorageSettings> {
	return apiRequest<StorageSettings>('/admin/storage', { method: 'DELETE' });
}

export function fetchEncryptionStatus(): Promise<EncryptionStatus> {
	return apiRequest<EncryptionStatus>('/admin/encryption');
}

export function applyEncryption(): Promise<EncryptionStatus> {
	return apiRequest<EncryptionStatus>('/admin/encryption/apply', { method: 'POST' });
}

export function fetchSignInProviders(): Promise<SignInProviderList> {
	return apiRequest<SignInProviderList>('/admin/sign-in-providers');
}

export function createSignInProvider(input: SignInProviderInput): Promise<SignInProviderList> {
	return apiRequest<SignInProviderList>('/admin/sign-in-providers', { method: 'POST', body: input });
}

export function updateSignInProvider(providerId: string, input: SignInProviderInput): Promise<SignInProviderList> {
	return apiRequest<SignInProviderList>(`/admin/sign-in-providers/${encodeURIComponent(providerId)}`, {
		method: 'PUT',
		body: input
	});
}

export function deleteSignInProvider(providerId: string): Promise<void> {
	return apiRequest<void>(`/admin/sign-in-providers/${encodeURIComponent(providerId)}`, { method: 'DELETE' });
}

export function removeBrandingAsset(asset: BrandingAsset): Promise<void> {
	return apiRequest<void>(`/admin/branding/${asset}`, { method: 'DELETE' });
}

export async function uploadBrandingAsset(asset: BrandingAsset, file: File): Promise<void> {
	const headers: Record<string, string> = { 'Content-Type': 'application/octet-stream' };
	const csrfToken = getCsrfToken();
	if (csrfToken) {
		headers['X-CSRF-Token'] = csrfToken;
	}
	const response = await fetch(`/api/v1/admin/branding/${asset}`, {
		method: 'PUT',
		headers,
		body: file,
		credentials: 'same-origin'
	});
	if (!response.ok) {
		const payload = await response.json().catch(() => null);
		throw new ApiError(response.status, payload?.error?.code ?? 'unknown_error', payload?.error?.message ?? response.statusText);
	}
}
