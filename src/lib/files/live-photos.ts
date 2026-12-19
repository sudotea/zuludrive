import type { NodeView } from '$lib/api/nodes';

const MOTION_PHOTO_TYPES = ['image/jpeg', 'image/heic', 'image/heif'];
const MAX_MOTION_PHOTO_BYTES = 40 * 1024 * 1024;
const FILE_TYPE_BOX = [0x66, 0x74, 0x79, 0x70];
const SMALLEST_BOX_SIZE = 8;
const LARGEST_FILE_TYPE_BOX_SIZE = 64;

function nameWithoutExtension(name: string): string {
	const dot = name.lastIndexOf('.');
	return (dot > 0 ? name.slice(0, dot) : name).toLowerCase();
}

export function findPairedVideo(photo: NodeView, siblings: NodeView[]): NodeView | null {
	const stem = nameWithoutExtension(photo.name);
	return (
		siblings.find(
			(item) => item.id !== photo.id && item.category === 'video' && nameWithoutExtension(item.name) === stem
		) ?? null
	);
}

export function mayHoldMotionVideo(photo: NodeView): boolean {
	return MOTION_PHOTO_TYPES.includes(photo.mime ?? '') && photo.size_bytes <= MAX_MOTION_PHOTO_BYTES;
}

function readBoxSize(bytes: Uint8Array, offset: number): number {
	return ((bytes[offset] << 24) | (bytes[offset + 1] << 16) | (bytes[offset + 2] << 8) | bytes[offset + 3]) >>> 0;
}

function matchesFileTypeBox(bytes: Uint8Array, offset: number): boolean {
	return FILE_TYPE_BOX.every((value, index) => bytes[offset + index] === value);
}

export function extractMotionVideo(buffer: ArrayBuffer): Blob | null {
	const bytes = new Uint8Array(buffer);
	for (let offset = bytes.length - FILE_TYPE_BOX.length; offset > SMALLEST_BOX_SIZE; offset -= 1) {
		if (!matchesFileTypeBox(bytes, offset)) continue;
		const boxStart = offset - 4;
		const boxSize = readBoxSize(bytes, boxStart);
		if (boxStart > 0 && boxSize >= SMALLEST_BOX_SIZE && boxSize <= LARGEST_FILE_TYPE_BOX_SIZE) {
			return new Blob([bytes.slice(boxStart)], { type: 'video/mp4' });
		}
	}
	return null;
}
