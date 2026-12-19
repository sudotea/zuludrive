import { apiRequest } from './client';
import type { ApiResponse } from './types';

export type SshKey = ApiResponse<'SshKeyRow'>;

export type AppPassword = ApiResponse<'AppPasswordRow'>;

export type SftpAccess = ApiResponse<'SftpAccess'>;

export function fetchSftpAccess(): Promise<SftpAccess> {
	return apiRequest<SftpAccess>('/me/sftp');
}

export function addSshKey(name: string, publicKey: string): Promise<void> {
	return apiRequest<void>('/me/ssh-keys', { method: 'POST', body: { name, public_key: publicKey } });
}

export function removeSshKey(keyId: string): Promise<void> {
	return apiRequest<void>(`/me/ssh-keys/${encodeURIComponent(keyId)}`, { method: 'DELETE' });
}

export function createAppPassword(name: string): Promise<{ id: string; password: string }> {
	return apiRequest<{ id: string; password: string }>('/me/app-passwords', { method: 'POST', body: { name } });
}

export function revokeAppPassword(passwordId: string): Promise<void> {
	return apiRequest<void>(`/me/app-passwords/${encodeURIComponent(passwordId)}`, { method: 'DELETE' });
}
