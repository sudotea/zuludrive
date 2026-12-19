import { apiRequest } from './client';
import type { SessionResponse } from './session';
import { createPasskey, getPasskey, type CreationOptionsJson, type RequestOptionsJson } from '$lib/passkeys/webauthn';
import type { ApiResponse } from './types';

export type PasskeySummary = ApiResponse<'PasskeySummary'>;

export type PasskeyList = ApiResponse<'PasskeyList'>;

export type RegisteredPasskey = ApiResponse<'RegisteredPasskey'>;

export type SecondFactorOptions = ApiResponse<'SecondFactorOptions'>;

type PasskeyChallenge<Options> = {
	ceremony_token: string;
	options: Options;
};

export function fetchPasskeys(): Promise<PasskeyList> {
	return apiRequest<PasskeyList>('/me/passkeys');
}

export async function registerPasskey(name: string): Promise<RegisteredPasskey> {
	const challenge = await apiRequest<PasskeyChallenge<CreationOptionsJson>>('/me/passkeys/register', { method: 'POST' });
	const credential = await createPasskey(challenge.options);
	return apiRequest<RegisteredPasskey>('/me/passkeys/register/finish', {
		method: 'POST',
		body: { ceremony_token: challenge.ceremony_token, name, credential }
	});
}

export function renamePasskey(passkeyId: string, name: string): Promise<void> {
	return apiRequest<void>(`/me/passkeys/${encodeURIComponent(passkeyId)}`, { method: 'PATCH', body: { name } });
}

export function removePasskey(passkeyId: string, password: string | null): Promise<void> {
	return apiRequest<void>(`/me/passkeys/${encodeURIComponent(passkeyId)}`, { method: 'DELETE', body: { password } });
}

export async function signInWithPasskey(): Promise<SessionResponse> {
	const challenge = await apiRequest<PasskeyChallenge<RequestOptionsJson>>('/session/passkey', { method: 'POST' });
	const credential = await getPasskey(challenge.options);
	return apiRequest<SessionResponse>('/session/passkey/finish', {
		method: 'POST',
		body: { ceremony_token: challenge.ceremony_token, credential }
	});
}

export function fetchSecondFactorOptions(challengeToken: string): Promise<SecondFactorOptions> {
	return apiRequest<SecondFactorOptions>('/session/two-factor/options', {
		method: 'POST',
		body: { challenge_token: challengeToken }
	});
}

export async function completeSecondFactorWithPasskey(challengeToken: string): Promise<SessionResponse> {
	const challenge = await apiRequest<PasskeyChallenge<RequestOptionsJson>>('/session/two-factor/passkey', {
		method: 'POST',
		body: { challenge_token: challengeToken }
	});
	const credential = await getPasskey(challenge.options);
	return apiRequest<SessionResponse>('/session/two-factor/passkey/finish', {
		method: 'POST',
		body: { challenge_token: challengeToken, ceremony_token: challenge.ceremony_token, credential }
	});
}
