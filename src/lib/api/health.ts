import type { ApiResponse } from './types';

export type ServerHealth = ApiResponse<'HealthResponse'>;

export async function fetchServerHealth(): Promise<ServerHealth | null> {
	try {
		const response = await fetch('/healthz');
		if (!response.ok) {
			return null;
		}
		return (await response.json()) as ServerHealth;
	} catch {
		return null;
	}
}
