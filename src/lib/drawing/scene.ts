export const DRAWING_EXTENSION = 'excalidraw';

export const EMPTY_DRAWING = JSON.stringify({
	type: 'excalidraw',
	version: 2,
	source: 'zuludrive',
	elements: [],
	appState: { gridSize: null, viewBackgroundColor: '#ffffff' },
	files: {}
});

export function isDrawing(name: string): boolean {
	return name.toLowerCase().endsWith(`.${DRAWING_EXTENSION}`);
}

export function drawingHref(fileId: string): string {
	return `/draw/${encodeURIComponent(fileId)}`;
}

export type SceneElement = {
	id: string;
	version: number;
	isDeleted?: boolean;
};

export function changedSince<T extends SceneElement>(elements: readonly T[], knownVersions: Map<string, number>): T[] {
	return elements.filter((element) => (knownVersions.get(element.id) ?? -1) < element.version);
}

export function rememberVersions(elements: readonly SceneElement[], knownVersions: Map<string, number>) {
	for (const element of elements) {
		const known = knownVersions.get(element.id) ?? -1;
		if (element.version > known) knownVersions.set(element.id, element.version);
	}
}
