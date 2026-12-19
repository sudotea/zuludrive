import { apiRequest } from './client';

export type StorageUsage = {
	used_bytes: number;
	limit_bytes: number | null;
};

export function fetchStorageUsage(): Promise<StorageUsage> {
	return apiRequest<StorageUsage>('/me/storage');
}
