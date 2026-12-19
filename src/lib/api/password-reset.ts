import { apiRequest } from './client';

export function requestPasswordReset(email: string): Promise<void> {
	return apiRequest<void>('/password-reset', { method: 'POST', body: { email } });
}

export function completePasswordReset(token: string, password: string): Promise<void> {
	return apiRequest<void>('/password-reset/complete', { method: 'POST', body: { token, password } });
}
