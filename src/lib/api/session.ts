import { apiRequest } from './client';
import type { ApiResponse } from './types';

export type UserProfile = ApiResponse<'UserProfile'>;

export type SessionResponse = ApiResponse<'SessionResponse'>;

export type SecondFactorChallenge = ApiResponse<'SecondFactorChallenge'>;

export type LoginResponse = ApiResponse<'LoginResponse'>;

export function needsSecondFactor(response: LoginResponse): response is SecondFactorChallenge {
	return 'two_factor_required' in response;
}

export function fetchSession(): Promise<SessionResponse> {
	return apiRequest<SessionResponse>('/session');
}

export function createSession(email: string, password: string): Promise<LoginResponse> {
	return apiRequest<LoginResponse>('/session', {
		method: 'POST',
		body: { email, password }
	});
}

export function completeSecondFactor(challengeToken: string, code: string): Promise<SessionResponse> {
	return apiRequest<SessionResponse>('/session/two-factor', {
		method: 'POST',
		body: { challenge_token: challengeToken, code }
	});
}

export function deleteSession(): Promise<void> {
	return apiRequest<void>('/session', { method: 'DELETE' });
}
