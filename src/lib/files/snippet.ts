const MATCH_START = '\u0002';
const MATCH_END = '\u0003';

export type SnippetPart = { text: string; isMatch: boolean };

export function snippetParts(snippet: string): SnippetPart[] {
	const parts: SnippetPart[] = [];
	for (const [index, segment] of snippet.split(MATCH_START).entries()) {
		if (index === 0) {
			if (segment) parts.push({ text: segment, isMatch: false });
			continue;
		}
		const endIndex = segment.indexOf(MATCH_END);
		if (endIndex === -1) {
			parts.push({ text: segment, isMatch: true });
			continue;
		}
		parts.push({ text: segment.slice(0, endIndex), isMatch: true });
		const rest = segment.slice(endIndex + 1);
		if (rest) parts.push({ text: rest, isMatch: false });
	}
	return parts;
}
