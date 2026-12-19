import { apiRequest } from './client';
import type { ApiResponse } from './types';

export type SignInProvider = ApiResponse<'ProviderSummary'>;

export type LinkedIdentity = ApiResponse<'LinkedIdentityView'>;

export type IdentityOverview = ApiResponse<'IdentityOverview'>;

export function fetchSignInProviders(): Promise<SignInProvider[]> {
	return apiRequest<SignInProvider[]>('/auth/providers');
}

export function providerSignInUrl(providerId: string): string {
	return `/api/v1/auth/oidc/${encodeURIComponent(providerId)}/start`;
}

export function fetchIdentities(): Promise<IdentityOverview> {
	return apiRequest<IdentityOverview>('/me/identities');
}

export function startLinking(providerId: string): Promise<{ redirect_url: string }> {
	return apiRequest<{ redirect_url: string }>(`/me/identities/link/${encodeURIComponent(providerId)}`, {
		method: 'POST'
	});
}

export function unlinkIdentity(identityId: string): Promise<void> {
	return apiRequest<void>(`/me/identities/${encodeURIComponent(identityId)}`, { method: 'DELETE' });
}
