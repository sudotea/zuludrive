import { apiRequest } from './client';
import type { SessionResponse } from './session';
import type { ApiRequest, ApiResponse } from './types';

export type SetupStatus = ApiResponse<'SetupStatus'>;

export type SetupInput = ApiRequest<'SetupBody'>;

export function fetchSetupStatus(): Promise<SetupStatus> {
	return apiRequest<SetupStatus>('/setup');
}

export function completeSetup(input: SetupInput): Promise<SessionResponse> {
	return apiRequest<SessionResponse>('/setup', { method: 'POST', body: input });
}
