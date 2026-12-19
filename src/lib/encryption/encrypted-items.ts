import type { NodeView } from '$lib/api/nodes';
import { decryptName } from './crypto';

type FileKind = { category: string; mime: string };

const UNREADABLE_NAME = 'Unreadable item';

const KINDS: Record<string, FileKind> = {
	jpg: { category: 'image', mime: 'image/jpeg' },
	jpeg: { category: 'image', mime: 'image/jpeg' },
	png: { category: 'image', mime: 'image/png' },
	gif: { category: 'image', mime: 'image/gif' },
	webp: { category: 'image', mime: 'image/webp' },
	avif: { category: 'image', mime: 'image/avif' },
	svg: { category: 'image', mime: 'image/svg+xml' },
	bmp: { category: 'image', mime: 'image/bmp' },
	mp4: { category: 'video', mime: 'video/mp4' },
	webm: { category: 'video', mime: 'video/webm' },
	mov: { category: 'video', mime: 'video/quicktime' },
	mp3: { category: 'audio', mime: 'audio/mpeg' },
	m4a: { category: 'audio', mime: 'audio/mp4' },
	ogg: { category: 'audio', mime: 'audio/ogg' },
	wav: { category: 'audio', mime: 'audio/wav' },
	flac: { category: 'audio', mime: 'audio/flac' },
	pdf: { category: 'pdf', mime: 'application/pdf' },
	txt: { category: 'text', mime: 'text/plain' },
	md: { category: 'text', mime: 'text/markdown' },
	csv: { category: 'spreadsheet', mime: 'text/csv' },
	json: { category: 'code', mime: 'application/json' },
	docx: { category: 'document', mime: 'application/vnd.openxmlformats-officedocument.wordprocessingml.document' },
	xlsx: { category: 'spreadsheet', mime: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet' },
	pptx: { category: 'presentation', mime: 'application/vnd.openxmlformats-officedocument.presentationml.presentation' },
	zip: { category: 'archive', mime: 'application/zip' },
	epub: { category: 'other', mime: 'application/epub+zip' }
};

export function kindForName(name: string): FileKind {
	const extension = name.split('.').pop()?.toLowerCase() ?? '';
	return KINDS[extension] ?? { category: 'other', mime: 'application/octet-stream' };
}

export async function decryptItem(folderKey: CryptoKey, item: NodeView): Promise<NodeView> {
	const name = (await decryptName(folderKey, item.name)) ?? UNREADABLE_NAME;
	if (item.kind === 'folder') return { ...item, name };
	const kind = kindForName(name);
	return { ...item, name, category: kind.category, mime: kind.mime, preview_url: null };
}

export function decryptItems(folderKey: CryptoKey, items: NodeView[]): Promise<NodeView[]> {
	return Promise.all(items.map((item) => decryptItem(folderKey, item)));
}
