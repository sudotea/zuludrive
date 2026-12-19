import { uploadThumbnail } from '$lib/api/thumbnails';
import { loadFileText } from '$lib/api/editing';
import type { NodeView } from '$lib/api/nodes';

const THUMBNAIL_EDGE = 800;
const ASSET_PATH = '/excalidraw/';

type SceneElement = { isDeleted?: boolean };

const attempts = new Map<string, Promise<boolean>>();

async function loadExcalidraw() {
	(window as unknown as { EXCALIDRAW_ASSET_PATH: string }).EXCALIDRAW_ASSET_PATH = ASSET_PATH;
	return import('@excalidraw/excalidraw');
}

export async function renderDrawingThumbnail(
	elements: readonly SceneElement[],
	appState: Record<string, unknown>,
	files: Record<string, unknown>
): Promise<Blob | null> {
	const visible = elements.filter((element) => !element.isDeleted);
	if (visible.length === 0) return null;
	const { exportToBlob } = await loadExcalidraw();
	return exportToBlob({
		elements: visible as Parameters<typeof exportToBlob>[0]['elements'],
		appState: { ...appState, exportBackground: true, viewBackgroundColor: appState.viewBackgroundColor ?? '#ffffff' } as Parameters<
			typeof exportToBlob
		>[0]['appState'],
		files: files as Parameters<typeof exportToBlob>[0]['files'],
		mimeType: 'image/png',
		maxWidthOrHeight: THUMBNAIL_EDGE
	});
}

export async function sendDrawingThumbnail(
	fileId: string,
	elements: readonly SceneElement[],
	appState: Record<string, unknown>,
	files: Record<string, unknown>
): Promise<boolean> {
	const image = await renderDrawingThumbnail(elements, appState, files);
	return image ? uploadThumbnail(fileId, image) : false;
}

async function thumbnailFromStored(file: NodeView): Promise<boolean> {
	const { restore } = await loadExcalidraw();
	const restored = restore(JSON.parse((await loadFileText(file.id)) || '{}'), null, null);
	return sendDrawingThumbnail(
		file.id,
		restored.elements as unknown as SceneElement[],
		restored.appState as unknown as Record<string, unknown>,
		(restored.files ?? {}) as Record<string, unknown>
	);
}

export function thumbnailFromStoredDrawing(file: NodeView): Promise<boolean> {
	const key = `${file.id}:${file.updated_at}`;
	const existing = attempts.get(key);
	if (existing) return existing;
	const attempt = thumbnailFromStored(file).catch(() => false);
	attempts.set(key, attempt);
	return attempt;
}
