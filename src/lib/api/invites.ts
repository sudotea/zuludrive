import { apiRequest } from './client';
import type { SessionResponse } from './session';
import type { ApiRequest, ApiResponse } from './types';

export type InviteInfo = ApiResponse<'InviteInfo'>;

export type NewAccountDetails = ApiRequest<'NewAccountDetails'>;

export function fetchInviteInfo(token: string): Promise<InviteInfo> {
	return apiRequest<InviteInfo>('/invites/info', { method: 'POST', body: { token } });
}

export function acceptInvite(token: string, details: NewAccountDetails): Promise<SessionResponse> {
	return apiRequest<SessionResponse>('/invites/accept', { method: 'POST', body: { token, ...details } });
}

export function signUp(details: NewAccountDetails): Promise<SessionResponse> {
	return apiRequest<SessionResponse>('/signup', { method: 'POST', body: details });
}
