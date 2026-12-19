import { goto } from '$app/navigation';

const API_BASE = '/api/v1';
const PATHS_WITHOUT_LOGIN_REDIRECT = ['/session', '/setup', '/public/', '/auth/', '/password-reset', '/invites/', '/signup'];

export class ApiError extends Error {
	readonly status: number;
	readonly code: string;

	constructor(status: number, code: string, message: string) {
		super(message);
		this.status = status;
		this.code = code;
	}
}

type ErrorPayload = {
	error?: {
		code?: string;
		message?: string;
	};
};

type RequestOptions = {
	method?: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';
	body?: unknown;
};

let csrfToken: string | null = null;
let twoFactorSetupHandler: (() => void) | null = null;
let passwordChangeHandler: (() => void) | null = null;

export function onTwoFactorSetupRequired(handler: () => void) {
	twoFactorSetupHandler = handler;
}

export function onPasswordChangeRequired(handler: () => void) {
	passwordChangeHandler = handler;
}

export function setCsrfToken(token: string | null) {
	csrfToken = token;
}

export function getCsrfToken(): string | null {
	return csrfToken;
}

function buildHeaders(method: string, hasBody: boolean): Record<string, string> {
	const headers: Record<string, string> = { Accept: 'application/json' };
	if (hasBody) {
		headers['Content-Type'] = 'application/json';
	}
	if (method !== 'GET' && csrfToken) {
		headers['X-CSRF-Token'] = csrfToken;
	}
	return headers;
}

function shouldRedirectToLogin(path: string, status: number): boolean {
	return status === 401 && !PATHS_WITHOUT_LOGIN_REDIRECT.some((prefix) => path.startsWith(prefix));
}

export async function apiRequest<T>(path: string, options: RequestOptions = {}): Promise<T> {
	const method = options.method ?? 'GET';
	const hasBody = options.body !== undefined;

	const response = await fetch(`${API_BASE}${path}`, {
		method,
		headers: buildHeaders(method, hasBody),
		credentials: 'same-origin',
		body: hasBody ? JSON.stringify(options.body) : undefined
	});

	if (response.status === 204) {
		return undefined as T;
	}

	const payload: unknown = await response.json().catch(() => null);

	if (!response.ok) {
		const errorPayload = (payload ?? {}) as ErrorPayload;
		if (shouldRedirectToLogin(path, response.status)) {
			setCsrfToken(null);
			await goto('/login');
		}
		if (errorPayload.error?.code === 'two_factor_setup_required') {
			twoFactorSetupHandler?.();
		}
		if (errorPayload.error?.code === 'password_change_required') {
			passwordChangeHandler?.();
		}
		throw new ApiError(
			response.status,
			errorPayload.error?.code ?? 'unknown_error',
			errorPayload.error?.message ?? response.statusText
		);
	}

	return payload as T;
}

export function errorMessage(error: unknown): string {
	if (error instanceof ApiError) {
		return error.message;
	}
	return 'Could not reach the server';
}
