import type JSZip from 'jszip';

export type EpubChapter = {
	path: string;
	title: string;
};

export type EpubChapterContent = {
	html: string;
	styles: string;
	imageUrls: string[];
};

export type EpubSearchHit = {
	chapterIndex: number;
	excerpt: string;
};

export type EpubBook = {
	title: string;
	chapters: EpubChapter[];
	readChapter: (index: number) => Promise<EpubChapterContent>;
	search: (text: string) => Promise<EpubSearchHit[]>;
};

const CONTAINER_PATH = 'META-INF/container.xml';
const EXCERPT_CHARACTERS_AROUND = 60;
const MAX_SEARCH_HITS = 100;

function folderOf(path: string): string {
	const slash = path.lastIndexOf('/');
	return slash === -1 ? '' : path.slice(0, slash + 1);
}

function resolvePath(fromFolder: string, relative: string): string {
	const withoutFragment = decodeURIComponent(relative.split('#')[0]);
	const parts = (fromFolder + withoutFragment).split('/');
	const resolved: string[] = [];
	for (const part of parts) {
		if (part === '..') resolved.pop();
		else if (part !== '.' && part !== '') resolved.push(part);
	}
	return resolved.join('/');
}

function parseXml(text: string): Document {
	return new DOMParser().parseFromString(text, 'application/xml');
}

function parseChapter(text: string): Document {
	const asXhtml = new DOMParser().parseFromString(text, 'application/xhtml+xml');
	if (!asXhtml.querySelector('parsererror')) return asXhtml;
	return new DOMParser().parseFromString(text, 'text/html');
}

async function readText(zip: JSZip, path: string): Promise<string | null> {
	const entry = zip.file(path);
	return entry ? entry.async('text') : null;
}

function tocTitlesFromNav(navDocument: Document, navFolder: string): Map<string, string> {
	const titles = new Map<string, string>();
	const navElements = [...navDocument.getElementsByTagName('nav')];
	const tocNav = navElements.find((nav) => (nav.getAttribute('epub:type') ?? '').includes('toc')) ?? navElements[0];
	for (const link of tocNav ? [...tocNav.getElementsByTagName('a')] : []) {
		const href = link.getAttribute('href');
		const label = link.textContent?.trim();
		if (!href || !label) continue;
		const path = resolvePath(navFolder, href);
		if (!titles.has(path)) titles.set(path, label);
	}
	return titles;
}

function tocTitlesFromNcx(ncxDocument: Document, ncxFolder: string): Map<string, string> {
	const titles = new Map<string, string>();
	for (const navPoint of [...ncxDocument.getElementsByTagName('navPoint')]) {
		const label = navPoint.getElementsByTagName('text')[0]?.textContent?.trim();
		const source = navPoint.getElementsByTagName('content')[0]?.getAttribute('src');
		if (!label || !source) continue;
		const path = resolvePath(ncxFolder, source);
		if (!titles.has(path)) titles.set(path, label);
	}
	return titles;
}

function mimeForImage(path: string): string {
	const extension = path.split('.').pop()?.toLowerCase() ?? '';
	const types: Record<string, string> = {
		jpg: 'image/jpeg',
		jpeg: 'image/jpeg',
		png: 'image/png',
		gif: 'image/gif',
		webp: 'image/webp',
		svg: 'image/svg+xml'
	};
	return types[extension] ?? 'application/octet-stream';
}

async function imageUrl(zip: JSZip, path: string): Promise<string | null> {
	const entry = zip.file(path);
	if (!entry) return null;
	const bytes = await entry.async('arraybuffer');
	return URL.createObjectURL(new Blob([bytes], { type: mimeForImage(path) }));
}

async function chapterContent(zip: JSZip, chapterPath: string): Promise<EpubChapterContent> {
	const text = (await readText(zip, chapterPath)) ?? '';
	const chapterDocument = parseChapter(text);
	const chapterFolder = folderOf(chapterPath);
	const imageUrls: string[] = [];

	const styleParts: string[] = [];
	for (const link of [...chapterDocument.querySelectorAll('link[rel~="stylesheet"][href]')]) {
		const css = await readText(zip, resolvePath(chapterFolder, link.getAttribute('href') ?? ''));
		if (css) styleParts.push(css);
	}
	for (const style of [...chapterDocument.querySelectorAll('style')]) {
		styleParts.push(style.textContent ?? '');
	}

	for (const image of [...chapterDocument.querySelectorAll('img[src]')]) {
		const url = await imageUrl(zip, resolvePath(chapterFolder, image.getAttribute('src') ?? ''));
		if (url) {
			imageUrls.push(url);
			image.setAttribute('src', url);
		} else {
			image.removeAttribute('src');
		}
	}
	for (const image of [...chapterDocument.getElementsByTagName('image')]) {
		const reference = image.getAttribute('href') ?? image.getAttributeNS('http://www.w3.org/1999/xlink', 'href');
		const url = reference ? await imageUrl(zip, resolvePath(chapterFolder, reference)) : null;
		image.removeAttributeNS('http://www.w3.org/1999/xlink', 'href');
		if (url) {
			imageUrls.push(url);
			image.setAttribute('href', url);
		}
	}

	const { default: DOMPurify } = await import('dompurify');
	const body = chapterDocument.body ?? chapterDocument.getElementsByTagName('body')[0];
	const html = DOMPurify.sanitize(body?.innerHTML ?? '', {
		FORBID_TAGS: ['style', 'link', 'form', 'input', 'button', 'iframe', 'object', 'embed'],
		ALLOWED_URI_REGEXP: /^(blob:|#)/i
	});
	const styles = styleParts.join('\n').replace(/@import[^;]*;/gi, '').replace(/url\([^)]*\)/gi, 'none');
	return { html, styles, imageUrls };
}

function excerptAround(text: string, position: number, length: number): string {
	const start = Math.max(0, position - EXCERPT_CHARACTERS_AROUND);
	const end = Math.min(text.length, position + length + EXCERPT_CHARACTERS_AROUND);
	const prefix = start > 0 ? '...' : '';
	const suffix = end < text.length ? '...' : '';
	return prefix + text.slice(start, end).replace(/\s+/g, ' ').trim() + suffix;
}

async function searchChapters(zip: JSZip, chapters: EpubChapter[], query: string): Promise<EpubSearchHit[]> {
	const needle = query.trim().toLowerCase();
	if (!needle) return [];
	const hits: EpubSearchHit[] = [];
	for (const [chapterIndex, chapter] of chapters.entries()) {
		const text = parseChapter((await readText(zip, chapter.path)) ?? '').body?.textContent ?? '';
		const lowered = text.toLowerCase();
		let position = lowered.indexOf(needle);
		while (position !== -1 && hits.length < MAX_SEARCH_HITS) {
			hits.push({ chapterIndex, excerpt: excerptAround(text, position, needle.length) });
			position = lowered.indexOf(needle, position + needle.length);
		}
		if (hits.length >= MAX_SEARCH_HITS) break;
	}
	return hits;
}

export async function openEpub(bytes: ArrayBuffer): Promise<EpubBook> {
	const { default: JSZipLoader } = await import('jszip');
	const zip = await JSZipLoader.loadAsync(bytes);

	const container = await readText(zip, CONTAINER_PATH);
	const packagePath = container ? parseXml(container).getElementsByTagName('rootfile')[0]?.getAttribute('full-path') : null;
	const packageText = packagePath ? await readText(zip, packagePath) : null;
	if (!packagePath || !packageText) throw new Error('This is not a valid EPUB book');

	const packageDocument = parseXml(packageText);
	const packageFolder = folderOf(packagePath);
	const manifest = new Map<string, { path: string; type: string; properties: string }>();
	for (const item of [...packageDocument.getElementsByTagName('item')]) {
		const id = item.getAttribute('id');
		const href = item.getAttribute('href');
		if (!id || !href) continue;
		manifest.set(id, {
			path: resolvePath(packageFolder, href),
			type: item.getAttribute('media-type') ?? '',
			properties: item.getAttribute('properties') ?? ''
		});
	}

	const navItem = [...manifest.values()].find((item) => item.properties.split(/\s+/).includes('nav'));
	const ncxId = packageDocument.getElementsByTagName('spine')[0]?.getAttribute('toc');
	const ncxItem = ncxId ? manifest.get(ncxId) : [...manifest.values()].find((item) => item.type === 'application/x-dtbncx+xml');
	let tocTitles = new Map<string, string>();
	if (navItem) {
		const navText = await readText(zip, navItem.path);
		if (navText) tocTitles = tocTitlesFromNav(parseChapter(navText), folderOf(navItem.path));
	}
	if (tocTitles.size === 0 && ncxItem) {
		const ncxText = await readText(zip, ncxItem.path);
		if (ncxText) tocTitles = tocTitlesFromNcx(parseXml(ncxText), folderOf(ncxItem.path));
	}

	const chapters: EpubChapter[] = [];
	for (const itemReference of [...packageDocument.getElementsByTagName('itemref')]) {
		const item = manifest.get(itemReference.getAttribute('idref') ?? '');
		if (!item || itemReference.getAttribute('linear') === 'no') continue;
		chapters.push({ path: item.path, title: tocTitles.get(item.path) ?? `Section ${chapters.length + 1}` });
	}
	if (chapters.length === 0) throw new Error('This book has no readable pages');

	const title = packageDocument.getElementsByTagName('dc:title')[0]?.textContent?.trim() ?? '';
	return {
		title,
		chapters,
		readChapter: (index) => chapterContent(zip, chapters[index].path),
		search: (text) => searchChapters(zip, chapters, text)
	};
}
