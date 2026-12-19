import { inlineUrl, type NodeView } from '$lib/api/nodes';
import { uploadThumbnail } from '$lib/api/thumbnails';

const LOAD_TIMEOUT_MS = 20_000;
const MAX_FRAME_WIDTH = 1280;
const JPEG_QUALITY = 0.85;
const SEEK_FRACTION = 0.1;
const MAX_SEEK_SECONDS = 3;

const attempts = new Map<string, Promise<boolean>>();
let queue: Promise<unknown> = Promise.resolve();

function waitFor(video: HTMLVideoElement, eventName: string): Promise<void> {
	return new Promise((resolve, reject) => {
		const timer = setTimeout(() => reject(new Error('Video took too long to load')), LOAD_TIMEOUT_MS);
		video.addEventListener(
			eventName,
			() => {
				clearTimeout(timer);
				resolve();
			},
			{ once: true }
		);
		video.addEventListener(
			'error',
			() => {
				clearTimeout(timer);
				reject(new Error('Video could not be decoded'));
			},
			{ once: true }
		);
	});
}

async function captureFrame(sourceUrl: string): Promise<Blob | null> {
	const video = document.createElement('video');
	video.muted = true;
	video.playsInline = true;
	video.preload = 'auto';
	video.src = sourceUrl;

	try {
		await waitFor(video, 'loadeddata');
		const duration = Number.isFinite(video.duration) ? video.duration : 0;
		video.currentTime = Math.min(duration * SEEK_FRACTION, MAX_SEEK_SECONDS);
		await waitFor(video, 'seeked');

		if (!video.videoWidth || !video.videoHeight) return null;
		const scale = Math.min(1, MAX_FRAME_WIDTH / video.videoWidth);
		const canvas = document.createElement('canvas');
		canvas.width = Math.round(video.videoWidth * scale);
		canvas.height = Math.round(video.videoHeight * scale);
		canvas.getContext('2d')?.drawImage(video, 0, 0, canvas.width, canvas.height);
		return await new Promise((resolve) => canvas.toBlob(resolve, 'image/jpeg', JPEG_QUALITY));
	} finally {
		video.removeAttribute('src');
		video.load();
	}
}

async function makeThumbnail(fileId: string, sourceUrl: string): Promise<boolean> {
	const image = await captureFrame(sourceUrl);
	return image ? uploadThumbnail(fileId, image) : false;
}

function enqueue(fileId: string, source: () => { url: string; release?: () => void }): Promise<boolean> {
	const previousAttempt = attempts.get(fileId);
	if (previousAttempt) return previousAttempt;

	const task = queue.then(async () => {
		const { url, release } = source();
		try {
			return await makeThumbnail(fileId, url);
		} catch {
			return false;
		} finally {
			release?.();
		}
	});
	queue = task;
	attempts.set(fileId, task);
	return task;
}

export function thumbnailFromUploadedFile(fileId: string, file: File): Promise<boolean> {
	return enqueue(fileId, () => {
		const url = URL.createObjectURL(file);
		return { url, release: () => URL.revokeObjectURL(url) };
	});
}

export function thumbnailFromStoredFile(file: NodeView): Promise<boolean> {
	return enqueue(file.id, () => ({ url: inlineUrl(file.id) }));
}
