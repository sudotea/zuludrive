import { EditorSelection, type EditorState, type Line } from '@codemirror/state';
import type { EditorView, KeyBinding } from '@codemirror/view';
import { syntaxTree } from '@codemirror/language';

export type MarkdownCommand = (view: EditorView) => boolean;

export type BlockType = 'paragraph' | 'h1' | 'h2' | 'h3' | 'h4' | 'h5' | 'h6' | 'code';

export type ListKind = 'bullet' | 'ordered' | 'task' | 'quote';

export type Format = 'bold' | 'italic' | 'strike' | 'code' | 'quote' | 'bullet' | 'ordered' | 'task' | 'link';

const HEADING_PREFIX = /^(\s{0,3})#{1,6}\s+/;
const LIST_PREFIXES: Record<ListKind, RegExp> = {
	task: /^(\s*)[-*+]\s+\[[ xX]\]\s+/,
	bullet: /^(\s*)[-*+]\s+(?!\[[ xX]\]\s)/,
	ordered: /^(\s*)\d+[.)]\s+/,
	quote: /^(\s*)>\s?/
};
const ANY_LIST_PREFIX = /^(\s*)(?:[-*+]\s+\[[ xX]\]\s+|[-*+]\s+|\d+[.)]\s+)/;

const NODE_FORMATS: Record<string, Format> = {
	StrongEmphasis: 'bold',
	Emphasis: 'italic',
	Strikethrough: 'strike',
	InlineCode: 'code',
	Blockquote: 'quote',
	Link: 'link'
};

function finish(view: EditorView, spec: Parameters<EditorView['dispatch']>[0]) {
	view.dispatch(spec);
	view.focus();
	return true;
}

function selectedLines(state: EditorState): Line[] {
	const lines = new Map<number, Line>();
	for (const range of state.selection.ranges) {
		const first = state.doc.lineAt(range.from).number;
		const last = state.doc.lineAt(range.to).number;
		for (let number = first; number <= last; number += 1) {
			lines.set(number, state.doc.line(number));
		}
	}
	return [...lines.values()];
}

export function toggleWrap(before: string, after = before): MarkdownCommand {
	return (view) => {
		const { state } = view;
		const transaction = state.changeByRange((range) => {
			const outsideBefore = state.sliceDoc(range.from - before.length, range.from);
			const outsideAfter = state.sliceDoc(range.to, range.to + after.length);
			if (outsideBefore === before && outsideAfter === after) {
				return {
					changes: [
						{ from: range.from - before.length, to: range.from },
						{ from: range.to, to: range.to + after.length }
					],
					range: EditorSelection.range(range.from - before.length, range.to - before.length)
				};
			}
			const selected = state.sliceDoc(range.from, range.to);
			if (selected.length >= before.length + after.length && selected.startsWith(before) && selected.endsWith(after)) {
				const inner = selected.slice(before.length, selected.length - after.length);
				return {
					changes: { from: range.from, to: range.to, insert: inner },
					range: EditorSelection.range(range.from, range.from + inner.length)
				};
			}
			return {
				changes: [
					{ from: range.from, insert: before },
					{ from: range.to, insert: after }
				],
				range: EditorSelection.range(range.from + before.length, range.to + before.length)
			};
		});
		return finish(view, state.update(transaction, { scrollIntoView: true, userEvent: 'input.format' }));
	};
}

function headingLevel(type: BlockType): number {
	return type.startsWith('h') ? Number(type.slice(1)) : 0;
}

export function setBlockType(type: BlockType): MarkdownCommand {
	return (view) => {
		const { state } = view;
		const lines = selectedLines(state);
		if (type === 'code') {
			const first = lines[0];
			const last = lines[lines.length - 1];
			const body = state.sliceDoc(first.from, last.to);
			return finish(view, {
				changes: { from: first.from, to: last.to, insert: `\`\`\`\n${body}\n\`\`\`` },
				selection: EditorSelection.cursor(first.from + 4 + body.length),
				userEvent: 'input.format'
			});
		}
		const level = headingLevel(type);
		const changes = lines.map((line) => {
			const existing = line.text.match(HEADING_PREFIX);
			const prefix = level > 0 ? `${'#'.repeat(level)} ` : '';
			return { from: line.from, to: line.from + (existing ? existing[0].length : 0), insert: prefix };
		});
		return finish(view, { changes, userEvent: 'input.format' });
	};
}

export function toggleList(kind: ListKind): MarkdownCommand {
	return (view) => {
		const { state } = view;
		const lines = selectedLines(state).filter((line, index, all) => all.length === 1 || line.text.trim().length > 0 || index === 0);
		const pattern = LIST_PREFIXES[kind];
		const alreadyAll = lines.every((line) => pattern.test(line.text));
		const changes = lines.map((line, index) => {
			const existing = line.text.match(pattern);
			if (alreadyAll && existing) {
				return { from: line.from + existing[1].length, to: line.from + existing[0].length, insert: '' };
			}
			const other = kind === 'quote' ? null : line.text.match(ANY_LIST_PREFIX);
			const indent = (other ?? line.text.match(/^\s*/))![1] ?? '';
			const removeLength = other ? other[0].length : indent.length;
			const marker = kind === 'bullet' ? '- ' : kind === 'task' ? '- [ ] ' : kind === 'ordered' ? `${index + 1}. ` : '> ';
			return { from: line.from, to: line.from + removeLength, insert: `${indent}${marker}` };
		});
		return finish(view, { changes, userEvent: 'input.format' });
	};
}

function insertAroundSelection(build: (selected: string) => { text: string; selectFrom: number; selectTo: number }): MarkdownCommand {
	return (view) => {
		const { state } = view;
		const transaction = state.changeByRange((range) => {
			const { text, selectFrom, selectTo } = build(state.sliceDoc(range.from, range.to));
			return {
				changes: { from: range.from, to: range.to, insert: text },
				range: EditorSelection.range(range.from + selectFrom, range.from + selectTo)
			};
		});
		return finish(view, state.update(transaction, { scrollIntoView: true, userEvent: 'input.format' }));
	};
}

const URL_PLACEHOLDER = 'https://';

export const insertLink = insertAroundSelection((selected) => {
	const label = selected || 'link text';
	const text = `[${label}](${URL_PLACEHOLDER})`;
	const urlStart = label.length + 3;
	return selected
		? { text, selectFrom: urlStart, selectTo: urlStart + URL_PLACEHOLDER.length }
		: { text, selectFrom: 1, selectTo: 1 + label.length };
});

export const insertImage = insertAroundSelection((selected) => {
	const label = selected || 'description';
	const text = `![${label}](${URL_PLACEHOLDER})`;
	const urlStart = label.length + 4;
	return { text, selectFrom: urlStart, selectTo: urlStart + URL_PLACEHOLDER.length };
});

export function insertSnippet(snippet: string, cursorOffset: number, selectLength = 0): MarkdownCommand {
	return insertAroundSelection(() => ({ text: snippet, selectFrom: cursorOffset, selectTo: cursorOffset + selectLength }));
}

function insertBlock(block: string, selectFrom: number, selectTo = selectFrom): MarkdownCommand {
	return (view) => {
		const { state } = view;
		const line = state.doc.lineAt(state.selection.main.to);
		const isEmptyLine = line.text.trim().length === 0;
		const from = isEmptyLine ? line.from : line.to;
		const prefix = isEmptyLine ? '' : '\n\n';
		const start = from + prefix.length;
		return finish(view, {
			changes: { from, to: line.to, insert: `${prefix}${block}` },
			selection: EditorSelection.range(start + selectFrom, start + selectTo),
			scrollIntoView: true,
			userEvent: 'input.format'
		});
	};
}

export const insertHorizontalRule = insertBlock('---\n\n', 5);

export function insertTable(rows: number, columns: number): MarkdownCommand {
	const header = `| ${Array.from({ length: columns }, (_, index) => `Column ${index + 1}`).join(' | ')} |`;
	const divider = `| ${Array.from({ length: columns }, () => '---').join(' | ')} |`;
	const body = Array.from({ length: rows }, () => `| ${Array.from({ length: columns }, () => '   ').join(' | ')} |`);
	return insertBlock([header, divider, ...body].join('\n') + '\n', 2, 2 + 'Column 1'.length);
}

export const toggleInlineMath = toggleWrap('$');

export const insertDisplayMath: MarkdownCommand = (view) => {
	const selected = view.state.sliceDoc(view.state.selection.main.from, view.state.selection.main.to);
	if (selected) return toggleWrap('$$\n', '\n$$')(view);
	return insertBlock('$$\n\n$$\n', 3)(view);
};

export const insertCodeBlock = setBlockType('code');

export function blockTypeAt(state: EditorState): BlockType {
	let node = syntaxTree(state).resolveInner(state.selection.main.head, -1);
	for (let current: typeof node | null = node; current; current = current.parent) {
		if (current.name === 'FencedCode' || current.name === 'CodeBlock') return 'code';
		const heading = current.name.match(/^(?:ATX|Setext)Heading(\d)$/);
		if (heading) return `h${heading[1]}` as BlockType;
	}
	node = syntaxTree(state).resolveInner(state.doc.lineAt(state.selection.main.head).from, 1);
	const heading = node.name.match(/^(?:ATX|Setext)Heading(\d)$/);
	return heading ? (`h${heading[1]}` as BlockType) : 'paragraph';
}

export function activeFormats(state: EditorState): Set<Format> {
	const formats = new Set<Format>();
	const head = state.selection.main.head;
	for (const side of [-1, 1] as const) {
		for (let node: ReturnType<typeof syntaxTree>['topNode'] | null = syntaxTree(state).resolveInner(head, side); node; node = node.parent) {
			const format = NODE_FORMATS[node.name];
			if (format) formats.add(format);
			if (node.name === 'ListItem' && node.parent) {
				const isTask = node.getChild('Task') !== null;
				if (isTask) formats.add('task');
				else formats.add(node.parent.name === 'OrderedList' ? 'ordered' : 'bullet');
			}
		}
	}
	return formats;
}

export const MARKDOWN_KEYMAP: KeyBinding[] = [
	{ key: 'Mod-b', run: toggleWrap('**') },
	{ key: 'Mod-i', run: toggleWrap('_') },
	{ key: 'Mod-e', run: toggleWrap('`') },
	{ key: 'Mod-Shift-x', run: toggleWrap('~~') },
	{ key: 'Mod-k', run: insertLink },
	{ key: 'Mod-Shift-7', run: toggleList('ordered') },
	{ key: 'Mod-Shift-8', run: toggleList('bullet') },
	{ key: 'Mod-Shift-9', run: toggleList('task') }
];
