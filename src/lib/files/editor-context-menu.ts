import { redo, redoDepth, selectAll, undo, undoDepth } from '@codemirror/commands';
import { openSearchPanel } from '@codemirror/search';
import type { EditorView } from '@codemirror/view';
import IconArrowClockwise from '~icons/ph/arrow-clockwise';
import IconArrowCounterClockwise from '~icons/ph/arrow-counter-clockwise';
import IconChatText from '~icons/ph/chat-text';
import IconClipboard from '~icons/ph/clipboard-text';
import IconCode from '~icons/ph/code';
import IconCopy from '~icons/ph/copy';
import IconLink from '~icons/ph/link-simple';
import IconMagnifyingGlass from '~icons/ph/magnifying-glass';
import IconScissors from '~icons/ph/scissors';
import IconSelectAll from '~icons/ph/selection-all';
import IconTextB from '~icons/ph/text-b';
import IconTextItalic from '~icons/ph/text-italic';
import IconTextStrikethrough from '~icons/ph/text-strikethrough';
import { insertLink, toggleWrap, type MarkdownCommand } from './markdown-commands';
import { MENU_SEPARATOR, type MenuEntry } from './menu';

export type EditorMenuOptions = {
	isMarkdown: boolean;
	oncomment?: () => void;
	onerror: (message: string) => void;
};

function selectedText(view: EditorView): string {
	return view.state.selection.ranges.map((range) => view.state.sliceDoc(range.from, range.to)).join('\n');
}

async function copySelection(view: EditorView, options: EditorMenuOptions) {
	try {
		await navigator.clipboard.writeText(selectedText(view));
	} catch {
		options.onerror('Copying needs clipboard access, use Ctrl+C instead');
	}
}

async function cutSelection(view: EditorView, options: EditorMenuOptions) {
	try {
		await navigator.clipboard.writeText(selectedText(view));
		view.dispatch({ ...view.state.replaceSelection(''), userEvent: 'delete.cut', scrollIntoView: true });
	} catch {
		options.onerror('Cutting needs clipboard access, use Ctrl+X instead');
	}
}

async function pasteText(view: EditorView, options: EditorMenuOptions) {
	try {
		const text = await navigator.clipboard.readText();
		view.dispatch({ ...view.state.replaceSelection(text), userEvent: 'input.paste', scrollIntoView: true });
	} catch {
		options.onerror('Pasting needs clipboard access, use Ctrl+V instead');
	}
}

export function command(view: EditorView, run: MarkdownCommand): () => void {
	return () => {
		run(view);
		view.focus();
	};
}

export function formattingEntries(view: EditorView): MenuEntry[] {
	return [
		{ label: 'Bold', icon: IconTextB, onselect: command(view, toggleWrap('**')) },
		{ label: 'Italic', icon: IconTextItalic, onselect: command(view, toggleWrap('_')) },
		{ label: 'Strikethrough', icon: IconTextStrikethrough, onselect: command(view, toggleWrap('~~')) },
		{ label: 'Inline code', icon: IconCode, onselect: command(view, toggleWrap('`')) },
		{ label: 'Link', icon: IconLink, onselect: command(view, insertLink) }
	];
}

function hasSelectedText(view: EditorView): boolean {
	return view.state.selection.ranges.some((range) => !range.empty);
}

export function clipboardEntries(view: EditorView, options: EditorMenuOptions): MenuEntry[] {
	const isReadOnly = view.state.readOnly;
	const hasSelection = hasSelectedText(view);
	const refocus = (action: () => Promise<void>) => () => action().finally(() => view.focus());
	return [
		{ label: 'Cut', icon: IconScissors, disabled: isReadOnly || !hasSelection, onselect: refocus(() => cutSelection(view, options)) },
		{ label: 'Copy', icon: IconCopy, disabled: !hasSelection, onselect: refocus(() => copySelection(view, options)) },
		{ label: 'Paste', icon: IconClipboard, disabled: isReadOnly, onselect: refocus(() => pasteText(view, options)) },
		{ label: 'Select all', icon: IconSelectAll, onselect: command(view, selectAll) }
	];
}

export function historyEntries(view: EditorView): MenuEntry[] {
	const isReadOnly = view.state.readOnly;
	return [
		{ label: 'Undo', icon: IconArrowCounterClockwise, disabled: isReadOnly || undoDepth(view.state) === 0, onselect: command(view, undo) },
		{ label: 'Redo', icon: IconArrowClockwise, disabled: isReadOnly || redoDepth(view.state) === 0, onselect: command(view, redo) }
	];
}

export function findEntry(view: EditorView): MenuEntry {
	return { label: 'Find and replace', icon: IconMagnifyingGlass, onselect: command(view, openSearchPanel) };
}

export function editorMenuEntries(view: EditorView, options: EditorMenuOptions): MenuEntry[] {
	const isReadOnly = view.state.readOnly;
	const entries: MenuEntry[] = [];
	if (options.oncomment && hasSelectedText(view)) {
		entries.push({ label: 'Comment', icon: IconChatText, onselect: options.oncomment }, MENU_SEPARATOR);
	}
	entries.push(...clipboardEntries(view, options));
	if (!isReadOnly) {
		entries.push(MENU_SEPARATOR, ...historyEntries(view));
	}
	if (options.isMarkdown && !isReadOnly) {
		entries.push(MENU_SEPARATOR, ...formattingEntries(view));
	}
	entries.push(MENU_SEPARATOR, findEntry(view));
	return entries;
}
