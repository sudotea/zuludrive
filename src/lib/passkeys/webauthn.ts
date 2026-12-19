type JsonObject = Record<string, unknown>;

type CredentialDescriptorJson = {
	id: string;
	type: string;
	transports?: string[];
};

export type CreationOptionsJson = {
	publicKey: JsonObject & {
		challenge: string;
		user: JsonObject & { id: string };
		excludeCredentials?: CredentialDescriptorJson[];
	};
};

export type RequestOptionsJson = {
	publicKey: JsonObject & {
		challenge: string;
		allowCredentials?: CredentialDescriptorJson[];
	};
};

export class PasskeyCancelledError extends Error {
	constructor() {
		super('The passkey request was cancelled');
	}
}

export function supportsPasskeys(): boolean {
	return typeof window !== 'undefined' && typeof window.PublicKeyCredential === 'function' && !!navigator.credentials;
}

function decodeBase64Url(value: string): ArrayBuffer {
	const base64 = value.replace(/-/g, '+').replace(/_/g, '/');
	const padded = base64 + '='.repeat((4 - (base64.length % 4)) % 4);
	const binary = atob(padded);
	const bytes = new Uint8Array(binary.length);
	for (let index = 0; index < binary.length; index++) {
		bytes[index] = binary.charCodeAt(index);
	}
	return bytes.buffer;
}

function encodeBase64Url(buffer: ArrayBuffer): string {
	const bytes = new Uint8Array(buffer);
	let binary = '';
	for (const byte of bytes) {
		binary += String.fromCharCode(byte);
	}
	return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function toDescriptors(descriptors: CredentialDescriptorJson[] | undefined): PublicKeyCredentialDescriptor[] | undefined {
	return descriptors?.map((descriptor) => ({
		...descriptor,
		type: 'public-key',
		id: decodeBase64Url(descriptor.id),
		transports: descriptor.transports as AuthenticatorTransport[] | undefined
	}));
}

function isCancellation(error: unknown): boolean {
	return error instanceof DOMException && (error.name === 'NotAllowedError' || error.name === 'AbortError');
}

async function callBrowser<T>(request: () => Promise<T>): Promise<T> {
	try {
		return await request();
	} catch (error) {
		if (isCancellation(error)) {
			throw new PasskeyCancelledError();
		}
		if (error instanceof DOMException && error.name === 'InvalidStateError') {
			throw new Error('This passkey is already added to your account');
		}
		throw error;
	}
}

export async function createPasskey(options: CreationOptionsJson): Promise<JsonObject> {
	const { publicKey } = options;
	const creationOptions = {
		...publicKey,
		challenge: decodeBase64Url(publicKey.challenge),
		user: { ...publicKey.user, id: decodeBase64Url(publicKey.user.id) },
		excludeCredentials: toDescriptors(publicKey.excludeCredentials)
	} as unknown as PublicKeyCredentialCreationOptions;

	const credential = (await callBrowser(() =>
		navigator.credentials.create({ publicKey: creationOptions })
	)) as PublicKeyCredential | null;
	if (!credential) {
		throw new PasskeyCancelledError();
	}
	const response = credential.response as AuthenticatorAttestationResponse;
	return {
		id: credential.id,
		rawId: encodeBase64Url(credential.rawId),
		type: credential.type,
		response: {
			attestationObject: encodeBase64Url(response.attestationObject),
			clientDataJSON: encodeBase64Url(response.clientDataJSON)
		},
		extensions: {}
	};
}

export async function getPasskey(options: RequestOptionsJson): Promise<JsonObject> {
	const { publicKey } = options;
	const requestOptions = {
		...publicKey,
		challenge: decodeBase64Url(publicKey.challenge),
		allowCredentials: toDescriptors(publicKey.allowCredentials)
	} as unknown as PublicKeyCredentialRequestOptions;

	const credential = (await callBrowser(() =>
		navigator.credentials.get({ publicKey: requestOptions })
	)) as PublicKeyCredential | null;
	if (!credential) {
		throw new PasskeyCancelledError();
	}
	const response = credential.response as AuthenticatorAssertionResponse;
	return {
		id: credential.id,
		rawId: encodeBase64Url(credential.rawId),
		type: credential.type,
		response: {
			authenticatorData: encodeBase64Url(response.authenticatorData),
			clientDataJSON: encodeBase64Url(response.clientDataJSON),
			signature: encodeBase64Url(response.signature),
			userHandle: response.userHandle ? encodeBase64Url(response.userHandle) : null
		},
		extensions: {}
	};
}
