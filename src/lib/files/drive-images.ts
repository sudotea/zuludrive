import type { NodeView } from '$lib/api/nodes';

const DRIVE_IMAGE_SOURCE = /^\/api\/v1\/files\/([A-Za-z0-9-]+)\/content$/;
const MAX_ORIGINAL_BYTES = 8 * 1024 * 1024;

const loadedImages = new Map<string, Promise<string | null>>();

function contentPath(fileId: string): string {
	return `/api/v1/files/${encodeURIComponent(fileId)}/content`;
}

function altText(name: string): string {
	const dot = name.lastIndexOf('.');
	const base = dot > 0 ? name.slice(0, dot) : name;
	return base.replace(/[[\]\\]/g, '');
}

export function driveImageMarkdown(file: NodeView): string {
	return `![${altText(file.name)}](${contentPath(file.id)})`;
}

function readAsDataUrl(blob: Blob): Promise<string> {
	return new Promise((resolve, reject) => {
		const reader = new FileReader();
		reader.onload = () => resolve(String(reader.result));
		reader.onerror = () => reject(reader.error);
		reader.readAsDataURL(blob);
	});
}

async function fetchImage(path: string): Promise<Blob | null> {
	const response = await fetch(path, { credentials: 'same-origin' });
	if (!response.ok) return null;
	const blob = await response.blob();
	return blob.type.startsWith('image/') ? blob : null;
}

async function loadImage(fileId: string): Promise<string | null> {
	try {
		const thumbnail = await fetchImage(`/api/v1/files/${encodeURIComponent(fileId)}/thumbnail?size=large`);
		if (thumbnail) return readAsDataUrl(thumbnail);
		const original = await fetchImage(contentPath(fileId));
		return original && original.size <= MAX_ORIGINAL_BYTES ? readAsDataUrl(original) : null;
	} catch {
		return null;
	}
}

function imageFor(fileId: string): Promise<string | null> {
	let pending = loadedImages.get(fileId);
	if (!pending) {
		pending = loadImage(fileId);
		loadedImages.set(fileId, pending);
	}
	return pending;
}

export async function resolveDriveImages(html: string): Promise<string> {
	const parsed = new DOMParser().parseFromString(html, 'text/html');
	const images = [...parsed.querySelectorAll('img')].filter((image) =>
		DRIVE_IMAGE_SOURCE.test(image.getAttribute('src') ?? '')
	);
	if (images.length === 0) return html;

	await Promise.all(
		images.map(async (image) => {
			const fileId = DRIVE_IMAGE_SOURCE.exec(image.getAttribute('src') ?? '')?.[1];
			const source = fileId ? await imageFor(fileId) : null;
			if (source) image.setAttribute('src', source);
		})
	);
	return parsed.body.innerHTML;
}
