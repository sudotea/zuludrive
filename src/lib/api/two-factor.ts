import { apiRequest } from './client';
import type { ApiResponse } from './types';

export type TwoFactorStatus = ApiResponse<'TwoFactorStatus'>;

export type AuthenticatorSetup = ApiResponse<'AuthenticatorSetup'>;

export type RecoveryCodes = ApiResponse<'RecoveryCodes'>;

export function fetchTwoFactorStatus(): Promise<TwoFactorStatus> {
	return apiRequest<TwoFactorStatus>('/me/two-factor');
}

export function beginAuthenticatorSetup(): Promise<AuthenticatorSetup> {
	return apiRequest<AuthenticatorSetup>('/me/two-factor/setup', { method: 'POST' });
}

export function confirmAuthenticator(code: string): Promise<RecoveryCodes> {
	return apiRequest<RecoveryCodes>('/me/two-factor/confirm', { method: 'POST', body: { code } });
}

export function disableTwoFactor(password: string): Promise<void> {
	return apiRequest<void>('/me/two-factor/disable', { method: 'POST', body: { password } });
}

export function regenerateRecoveryCodes(password: string): Promise<RecoveryCodes> {
	return apiRequest<RecoveryCodes>('/me/two-factor/recovery-codes', { method: 'POST', body: { password } });
}
