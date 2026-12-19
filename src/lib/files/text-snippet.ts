import type { NodeView } from '$lib/api/nodes';

const SNIPPET_BYTES = 1536;
const MAX_LINES = 14;

const cache = new Map<string, Promise<string[] | null>>();

async function fetchLines(file: NodeView): Promise<string[] | null> {
	const response = await fetch(`/api/v1/files/${encodeURIComponent(file.id)}/content`, {
		headers: { Range: `bytes=0-${SNIPPET_BYTES - 1}` },
		credentials: 'same-origin'
	});
	if (!response.ok) return null;
	const bytes = new Uint8Array(await response.arrayBuffer()).slice(0, SNIPPET_BYTES);
	if (bytes.includes(0)) return null;
	const text = new TextDecoder('utf-8', { fatal: false }).decode(bytes);
	return text.replace(/\r\n?/g, '\n').split('\n').slice(0, MAX_LINES);
}

export function textSnippet(file: NodeView): Promise<string[] | null> {
	const key = `${file.id}:${file.updated_at}`;
	let lines = cache.get(key);
	if (!lines) {
		lines = fetchLines(file).catch(() => null);
		cache.set(key, lines);
	}
	return lines;
}
