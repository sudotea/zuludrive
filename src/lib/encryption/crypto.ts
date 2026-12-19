export const ENCRYPTED_NAME_SUFFIX = '.zde';
export const KEY_ITERATIONS = 600_000;

const SALT_BYTES = 16;
const NAME_IV_BYTES = 12;
const NONCE_PREFIX_BYTES = 8;
const CHUNK_BYTES = 1024 * 1024;
const TAG_BYTES = 16;
const FILE_MAGIC = new TextEncoder().encode('ZDE1');
const HEADER_BYTES = FILE_MAGIC.length + NONCE_PREFIX_BYTES;
const NAME_PURPOSE = new TextEncoder().encode('name');
const MAX_ENCRYPTED_NAME_BYTES = 255;

export type WrappedFolderKey = {
	salt: string;
	iterations: number;
	wrapped_key: string;
};

function toBase64(bytes: Uint8Array<ArrayBuffer>): string {
	let binary = '';
	bytes.forEach((byte) => (binary += String.fromCharCode(byte)));
	return btoa(binary);
}

function fromBase64(text: string): Uint8Array<ArrayBuffer> {
	return Uint8Array.from(atob(text), (character) => character.charCodeAt(0));
}

function toBase64Url(bytes: Uint8Array<ArrayBuffer>): string {
	return toBase64(bytes).replaceAll('+', '-').replaceAll('/', '_').replace(/=+$/, '');
}

function fromBase64Url(text: string): Uint8Array<ArrayBuffer> {
	const padded = text.replaceAll('-', '+').replaceAll('_', '/');
	return fromBase64(padded + '='.repeat((4 - (padded.length % 4)) % 4));
}

async function passwordKey(password: string, salt: Uint8Array<ArrayBuffer>, iterations: number): Promise<CryptoKey> {
	const material = await crypto.subtle.importKey('raw', new TextEncoder().encode(password), 'PBKDF2', false, ['deriveKey']);
	return crypto.subtle.deriveKey(
		{ name: 'PBKDF2', salt, iterations, hash: 'SHA-256' },
		material,
		{ name: 'AES-KW', length: 256 },
		false,
		['wrapKey', 'unwrapKey']
	);
}

export async function wrapFolderKey(folderKey: CryptoKey, password: string): Promise<WrappedFolderKey> {
	const salt = crypto.getRandomValues(new Uint8Array(SALT_BYTES));
	const keyEncryptionKey = await passwordKey(password, salt, KEY_ITERATIONS);
	const wrapped = await crypto.subtle.wrapKey('raw', folderKey, keyEncryptionKey, 'AES-KW');
	return { salt: toBase64(salt), iterations: KEY_ITERATIONS, wrapped_key: toBase64(new Uint8Array(wrapped)) };
}

export async function newFolderKey(): Promise<CryptoKey> {
	return crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, true, ['encrypt', 'decrypt']);
}

export async function unwrapFolderKey(wrapped: WrappedFolderKey, password: string): Promise<CryptoKey | null> {
	const keyEncryptionKey = await passwordKey(password, fromBase64(wrapped.salt), wrapped.iterations);
	try {
		return await crypto.subtle.unwrapKey(
			'raw',
			fromBase64(wrapped.wrapped_key),
			keyEncryptionKey,
			'AES-KW',
			{ name: 'AES-GCM', length: 256 },
			true,
			['encrypt', 'decrypt']
		);
	} catch {
		return null;
	}
}

export function isEncryptedName(name: string): boolean {
	return name.endsWith(ENCRYPTED_NAME_SUFFIX);
}

export async function encryptName(folderKey: CryptoKey, name: string): Promise<string> {
	const iv = crypto.getRandomValues(new Uint8Array(NAME_IV_BYTES));
	const sealed = await crypto.subtle.encrypt(
		{ name: 'AES-GCM', iv, additionalData: NAME_PURPOSE },
		folderKey,
		new TextEncoder().encode(name)
	);
	const combined = new Uint8Array(iv.length + sealed.byteLength);
	combined.set(iv);
	combined.set(new Uint8Array(sealed), iv.length);
	const encrypted = toBase64Url(combined) + ENCRYPTED_NAME_SUFFIX;
	if (new TextEncoder().encode(encrypted).length > MAX_ENCRYPTED_NAME_BYTES) {
		throw new Error('This name is too long for an encrypted folder');
	}
	return encrypted;
}

export async function decryptName(folderKey: CryptoKey, encrypted: string): Promise<string | null> {
	if (!isEncryptedName(encrypted)) return null;
	try {
		const combined = fromBase64Url(encrypted.slice(0, -ENCRYPTED_NAME_SUFFIX.length));
		const opened = await crypto.subtle.decrypt(
			{ name: 'AES-GCM', iv: combined.slice(0, NAME_IV_BYTES), additionalData: NAME_PURPOSE },
			folderKey,
			combined.slice(NAME_IV_BYTES)
		);
		return new TextDecoder().decode(opened);
	} catch {
		return null;
	}
}

function chunkIv(noncePrefix: Uint8Array<ArrayBuffer>, chunkIndex: number): Uint8Array<ArrayBuffer> {
	const iv = new Uint8Array(NONCE_PREFIX_BYTES + 4);
	iv.set(noncePrefix);
	new DataView(iv.buffer).setUint32(NONCE_PREFIX_BYTES, chunkIndex);
	return iv;
}

function chunkLabel(isLast: boolean): Uint8Array<ArrayBuffer> {
	return new Uint8Array([isLast ? 1 : 0]);
}

export async function encryptFile(folderKey: CryptoKey, file: Blob): Promise<Blob> {
	const noncePrefix = crypto.getRandomValues(new Uint8Array(NONCE_PREFIX_BYTES));
	const parts: BlobPart[] = [FILE_MAGIC, noncePrefix];
	const chunkCount = Math.max(1, Math.ceil(file.size / CHUNK_BYTES));
	for (let chunkIndex = 0; chunkIndex < chunkCount; chunkIndex += 1) {
		const plain = await file.slice(chunkIndex * CHUNK_BYTES, (chunkIndex + 1) * CHUNK_BYTES).arrayBuffer();
		const sealed = await crypto.subtle.encrypt(
			{ name: 'AES-GCM', iv: chunkIv(noncePrefix, chunkIndex), additionalData: chunkLabel(chunkIndex === chunkCount - 1) },
			folderKey,
			plain
		);
		parts.push(new Uint8Array(sealed));
	}
	return new Blob(parts, { type: 'application/octet-stream' });
}

export async function decryptFile(folderKey: CryptoKey, encrypted: Blob, type = 'application/octet-stream'): Promise<Blob> {
	const header = new Uint8Array(await encrypted.slice(0, HEADER_BYTES).arrayBuffer());
	const hasMagic = FILE_MAGIC.every((byte, index) => header[index] === byte);
	if (!hasMagic) throw new Error('This file is not encrypted with ZuluDrive');
	const noncePrefix = header.slice(FILE_MAGIC.length, HEADER_BYTES);

	const sealedChunkBytes = CHUNK_BYTES + TAG_BYTES;
	const bodyBytes = encrypted.size - HEADER_BYTES;
	const chunkCount = Math.max(1, Math.ceil(bodyBytes / sealedChunkBytes));
	const parts: BlobPart[] = [];
	for (let chunkIndex = 0; chunkIndex < chunkCount; chunkIndex += 1) {
		const start = HEADER_BYTES + chunkIndex * sealedChunkBytes;
		const sealed = await encrypted.slice(start, start + sealedChunkBytes).arrayBuffer();
		try {
			const plain = await crypto.subtle.decrypt(
				{ name: 'AES-GCM', iv: chunkIv(noncePrefix, chunkIndex), additionalData: chunkLabel(chunkIndex === chunkCount - 1) },
				folderKey,
				sealed
			);
			parts.push(new Uint8Array(plain));
		} catch {
			throw new Error('This file could not be decrypted. It may be damaged');
		}
	}
	return new Blob(parts, { type });
}
