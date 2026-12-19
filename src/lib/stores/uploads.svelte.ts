import { getCsrfToken } from '$lib/api/client';
import type { OnConflict } from '$lib/api/nodes';
import { thumbnailFromUploadedFile } from '$lib/files/video-thumbnail';
import { notifyFolderChanged } from './file-events';

const MAX_PARALLEL_UPLOADS = 3;
const RESUMABLE_THRESHOLD_BYTES = 32 * 1024 * 1024;
const CHUNK_BYTES = 8 * 1024 * 1024;
const MAX_CHUNK_ATTEMPTS = 6;
const RETRY_BASE_DELAY_MS = 1000;
const RESUMABLE_ENDPOINT = '/api/v1/uploads';
const UPLOAD_ENDPOINT = '/api/v1/files';

export type UploadStatus =
	| 'queued'
	| 'uploading'
	| 'conflict'
	| 'done'
	| 'skipped'
	| 'error'
	| 'canceled';

export type UploadItem = {
	id: number;
	name: string;
	parentId: string;
	size: number;
	loaded: number;
	status: UploadStatus;
	errorMessage: string;
	onConflict: OnConflict;
	shareToken?: string;
	uploaderName?: string;
	uploadId?: string;
};

class UploadAborted extends Error {}

function wait(milliseconds: number): Promise<void> {
	return new Promise((resolve) => setTimeout(resolve, milliseconds));
}

function jsonHeaders(): Record<string, string> {
	const headers: Record<string, string> = { 'Content-Type': 'application/json' };
	const csrfToken = getCsrfToken();
	if (csrfToken) headers['X-CSRF-Token'] = csrfToken;
	return headers;
}

async function jsonRequest<T>(method: string, url: string, body?: unknown): Promise<{ status: number; payload: T | null }> {
	const response = await fetch(url, {
		method,
		headers: jsonHeaders(),
		credentials: 'same-origin',
		body: body === undefined ? undefined : JSON.stringify(body)
	});
	const payload = (await response.json().catch(() => null)) as T | null;
	return { status: response.status, payload };
}

export type UploadProgress = {
	totalCount: number;
	completedCount: number;
	failedCount: number;
	loadedBytes: number;
	totalBytes: number;
};

type ResponsePayload = {
	outcome?: string;
	node?: { id?: string };
	error?: { code?: string; message?: string };
};

const UNFINISHED_STATUSES: UploadStatus[] = ['queued', 'uploading', 'conflict'];
const IGNORED_STATUSES: UploadStatus[] = ['canceled', 'skipped'];

function uploadUrl(item: UploadItem): string {
	if (item.shareToken) {
		const query = new URLSearchParams({ folder: item.parentId, name: item.name });
		if (item.uploaderName) {
			query.set('uploader', item.uploaderName);
		}
		return `/api/v1/public/shares/${encodeURIComponent(item.shareToken)}/files?${query}`;
	}
	const query = new URLSearchParams({
		parent: item.parentId,
		name: item.name,
		on_conflict: item.onConflict
	});
	return `${UPLOAD_ENDPOINT}?${query}`;
}

function parsePayload(text: string): ResponsePayload | null {
	try {
		return JSON.parse(text) as ResponsePayload;
	} catch {
		return null;
	}
}

class UploadQueue {
	items = $state<UploadItem[]>([]);
	isPanelOpen = $state(false);
	private files = new Map<number, File>();
	private requests = new Map<number, XMLHttpRequest>();
	private conflictPolicy: OnConflict | null = null;
	private nextId = 1;

	get pendingConflict(): UploadItem | undefined {
		return this.items.find((item) => item.status === 'conflict');
	}

	get unfinishedCount(): number {
		return this.items.filter((item) => UNFINISHED_STATUSES.includes(item.status)).length;
	}

	get isActive(): boolean {
		return this.unfinishedCount > 0;
	}

	get progress(): UploadProgress {
		const counted = this.items.filter((item) => !IGNORED_STATUSES.includes(item.status));
		return {
			totalCount: counted.length,
			completedCount: counted.filter((item) => item.status === 'done').length,
			failedCount: counted.filter((item) => item.status === 'error').length,
			totalBytes: counted.reduce((sum, item) => sum + item.size, 0),
			loadedBytes: counted.reduce(
				(sum, item) => sum + (item.status === 'done' ? item.size : item.loaded),
				0
			)
		};
	}

	add(files: Iterable<File>, parentId: string) {
		for (const file of files) {
			const id = this.nextId++;
			this.files.set(id, file);
			this.items.push({
				id,
				name: file.name,
				parentId,
				size: file.size,
				loaded: 0,
				status: 'queued',
				errorMessage: '',
				onConflict: this.conflictPolicy ?? 'fail'
			});
		}
		this.pump();
	}

	addToShare(files: Iterable<File>, shareToken: string, folderId: string, uploaderName?: string) {
		for (const file of files) {
			const id = this.nextId++;
			this.files.set(id, file);
			this.items.push({
				id,
				name: file.name,
				parentId: folderId,
				size: file.size,
				loaded: 0,
				status: 'queued',
				errorMessage: '',
				onConflict: 'keep_both',
				shareToken,
				uploaderName
			});
		}
		this.pump();
	}

	addVersion(file: File, parentId: string, existingName: string) {
		const id = this.nextId++;
		this.files.set(id, file);
		this.items.push({
			id,
			name: existingName,
			parentId,
			size: file.size,
			loaded: 0,
			status: 'queued',
			errorMessage: '',
			onConflict: 'replace'
		});
		this.pump();
	}

	togglePanel() {
		this.isPanelOpen = !this.isPanelOpen;
	}

	cancel(id: number) {
		const item = this.items.find((candidate) => candidate.id === id);
		if (!item) {
			return;
		}

		const request = this.requests.get(id);
		if (request) {
			request.abort();
			return;
		}

		if (item.status === 'queued' || item.status === 'conflict') {
			item.status = 'canceled';
			this.files.delete(id);
			this.pump();
		}
	}

	cancelAll() {
		for (const item of this.items) {
			if (UNFINISHED_STATUSES.includes(item.status)) {
				this.cancel(item.id);
			}
		}
	}

	resolveConflict(id: number, choice: OnConflict, applyToAll: boolean) {
		if (applyToAll) {
			this.conflictPolicy = choice;
		}

		for (const item of this.items) {
			const shouldResolve = item.id === id || applyToAll;
			if (shouldResolve && item.status === 'conflict') {
				item.onConflict = choice;
				item.status = 'queued';
			}
		}
		this.pump();
	}

	clearFinished() {
		this.items = this.items.filter((item) => UNFINISHED_STATUSES.includes(item.status));
		if (this.items.length === 0) {
			this.isPanelOpen = false;
		}
	}

	private pump() {
		let activeCount = this.items.filter((item) => item.status === 'uploading').length;

		while (activeCount < MAX_PARALLEL_UPLOADS) {
			const nextItem = this.items.find((item) => item.status === 'queued');
			if (!nextItem) {
				break;
			}
			this.start(nextItem);
			activeCount += 1;
		}

		if (this.unfinishedCount === 0) {
			this.conflictPolicy = null;
		}
	}

	private start(item: UploadItem) {
		const file = this.files.get(item.id);
		if (!file) {
			this.fail(item, 'File is no longer available');
			return;
		}
		if (!item.shareToken && (item.uploadId || file.size >= RESUMABLE_THRESHOLD_BYTES)) {
			this.startResumable(item, file);
			return;
		}

		item.status = 'uploading';
		item.loaded = 0;

		const request = new XMLHttpRequest();
		this.requests.set(item.id, request);
		request.open('PUT', uploadUrl(item));
		request.setRequestHeader('Content-Type', 'application/octet-stream');
		const csrfToken = getCsrfToken();
		if (csrfToken) {
			request.setRequestHeader('X-CSRF-Token', csrfToken);
		}

		request.upload.onprogress = (event) => {
			item.loaded = event.loaded;
		};
		request.onload = () => this.finish(item, request);
		request.onerror = () => this.fail(item, 'Network error');
		request.onabort = () => {
			item.status = 'canceled';
			this.cleanup(item);
		};

		request.send(file);
	}

	private sendChunk(item: UploadItem, chunk: Blob, offset: number): Promise<number> {
		return new Promise((resolve, reject) => {
			const request = new XMLHttpRequest();
			this.requests.set(item.id, request);
			request.open('PATCH', `${RESUMABLE_ENDPOINT}/${encodeURIComponent(item.uploadId ?? '')}`);
			request.setRequestHeader('Content-Type', 'application/octet-stream');
			request.setRequestHeader('Upload-Offset', String(offset));
			const csrfToken = getCsrfToken();
			if (csrfToken) request.setRequestHeader('X-CSRF-Token', csrfToken);
			request.upload.onprogress = (event) => {
				item.loaded = offset + event.loaded;
			};
			request.onload = () => {
				const payload = parsePayload(request.responseText) as { offset?: number } | null;
				if (request.status >= 200 && request.status < 300 && typeof payload?.offset === 'number') {
					resolve(payload.offset);
				} else if (request.status === 409) {
					reject(new Error('offset'));
				} else {
					reject(new UploadAborted((payload as ResponsePayload | null)?.error?.message ?? `Upload failed (${request.status})`));
				}
			};
			request.onerror = () => reject(new Error('network'));
			request.onabort = () => reject(new UploadAborted('canceled'));
			request.send(chunk);
		});
	}

	private async serverOffset(item: UploadItem): Promise<number> {
		const { status, payload } = await jsonRequest<{ offset: number }>('GET', `${RESUMABLE_ENDPOINT}/${encodeURIComponent(item.uploadId ?? '')}`);
		if (status !== 200 || !payload) throw new UploadAborted('The upload expired, try again');
		return payload.offset;
	}

	private async startResumable(item: UploadItem, file: File) {
		item.status = 'uploading';
		try {
			if (!item.uploadId) {
				const { status, payload } = await jsonRequest<{ id: string } & ResponsePayload>('POST', RESUMABLE_ENDPOINT, {
					parent: item.parentId,
					name: item.name,
					size_bytes: file.size,
					on_conflict: item.onConflict
				});
				if (status !== 201 || !payload?.id) {
					throw new UploadAborted(payload?.error?.message ?? `Upload failed (${status})`);
				}
				item.uploadId = payload.id;
			}

			let offset = await this.serverOffset(item);
			let attempts = 0;
			while (offset < file.size) {
				item.loaded = offset;
				try {
					offset = await this.sendChunk(item, file.slice(offset, offset + CHUNK_BYTES), offset);
					attempts = 0;
				} catch (error) {
					if (error instanceof UploadAborted) throw error;
					attempts += 1;
					if (attempts >= MAX_CHUNK_ATTEMPTS) throw new UploadAborted('Network error, the upload stopped after several tries');
					await wait(RETRY_BASE_DELAY_MS * 2 ** (attempts - 1));
					offset = await this.serverOffset(item);
				}
			}

			item.loaded = file.size;
			const { status, payload } = await jsonRequest<ResponsePayload>(
				'POST',
				`${RESUMABLE_ENDPOINT}/${encodeURIComponent(item.uploadId ?? '')}/finish`,
				{ on_conflict: item.onConflict }
			);
			this.requests.delete(item.id);
			this.settle(item, status, payload);
		} catch (error) {
			const message = error instanceof Error ? error.message : 'Upload failed';
			if (message === 'canceled') {
				item.status = 'canceled';
				if (item.uploadId) jsonRequest('DELETE', `${RESUMABLE_ENDPOINT}/${encodeURIComponent(item.uploadId)}`);
				this.cleanup(item);
			} else {
				this.fail(item, message);
			}
		}
	}

	private makeVideoThumbnail(item: UploadItem, payload: ResponsePayload | null) {
		const file = this.files.get(item.id);
		const nodeId = payload?.node?.id;
		if (item.status === 'done' && !item.shareToken && nodeId && file?.type.startsWith('video/')) {
			thumbnailFromUploadedFile(nodeId, file).then((wasStored) => {
				if (wasStored) notifyFolderChanged(item.parentId);
			});
		}
	}

	private finish(item: UploadItem, request: XMLHttpRequest) {
		this.settle(item, request.status, parsePayload(request.responseText));
	}

	private settle(item: UploadItem, status: number, payload: ResponsePayload | null) {
		if (status >= 200 && status < 300) {
			item.status = payload?.outcome === 'skipped' ? 'skipped' : 'done';
			item.loaded = item.size;
			this.makeVideoThumbnail(item, payload);
			this.cleanup(item);
			notifyFolderChanged(item.parentId);
			return;
		}

		const isNameConflict = status === 409 && payload?.error?.code === 'name_taken';
		if (isNameConflict && item.onConflict === 'fail') {
			this.requests.delete(item.id);
			if (this.conflictPolicy) {
				item.onConflict = this.conflictPolicy;
				item.status = 'queued';
			} else {
				item.status = 'conflict';
			}
			this.pump();
			return;
		}

		this.fail(item, payload?.error?.message ?? `Upload failed (${status})`);
	}

	private fail(item: UploadItem, message: string) {
		item.status = 'error';
		item.errorMessage = message;
		this.cleanup(item);
	}

	private cleanup(item: UploadItem) {
		this.requests.delete(item.id);
		this.files.delete(item.id);
		this.pump();
	}
}

export const uploads = new UploadQueue();
