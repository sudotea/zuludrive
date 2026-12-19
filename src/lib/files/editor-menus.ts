import type { EditorView } from '@codemirror/view';
import IconArrowLeft from '~icons/ph/arrow-left';
import IconChatText from '~icons/ph/chat-text';
import IconChats from '~icons/ph/chat-circle-text';
import IconCodeBlock from '~icons/ph/code-block';
import IconColumns from '~icons/ph/columns';
import IconCopySimple from '~icons/ph/copy-simple';
import IconDownload from '~icons/ph/download-simple';
import IconEye from '~icons/ph/eye';
import IconFloppyDisk from '~icons/ph/floppy-disk';
import IconClockCounterClockwise from '~icons/ph/clock-counter-clockwise';
import IconFunction from '~icons/ph/function';
import IconImage from '~icons/ph/image';
import IconImages from '~icons/ph/images';
import IconLink from '~icons/ph/link-simple';
import IconDivider from '~icons/ph/line-segment';
import IconMagnifyingGlassMinus from '~icons/ph/magnifying-glass-minus';
import IconMagnifyingGlassPlus from '~icons/ph/magnifying-glass-plus';
import IconPencil from '~icons/ph/pencil-simple';
import IconShare from '~icons/ph/share-network';
import IconSigma from '~icons/ph/sigma';
import IconSquare from '~icons/ph/square';
import IconTable from '~icons/ph/table';
import IconTextAa from '~icons/ph/text-aa';
import { clipboardEntries, command, findEntry, formattingEntries, historyEntries } from './editor-context-menu';
import { EDITOR_MODE_LABELS, type EditorLayout, type EditorMode } from './editor-modes';
import { canZoom, DEFAULT_ZOOM, nextZoom } from './editor-zoom';
import {
	insertCodeBlock,
	insertDisplayMath,
	insertHorizontalRule,
	insertImage,
	insertLink,
	insertTable,
	toggleInlineMath,
	type MarkdownCommand
} from './markdown-commands';
import { MENU_SEPARATOR, type IconComponent, type MenuEntry } from './menu';

const DEFAULT_TABLE_SIZE = 3;

export type EditorMenu = {
	label: string;
	entries: MenuEntry[];
};

export type EditorMenuContext = {
	view: EditorView | null;
	isMarkdown: boolean;
	canEdit: boolean;
	isDirty: boolean;
	canStartComment: boolean;
	modes: EditorMode[];
	mode: EditorMode;
	layout: EditorLayout;
	isPanelOpen: boolean;
	zoom: number;
	backHref: string | null;
	onsave: () => void;
	onsavecopy?: () => void;
	ondownload?: () => void;
	onhistory?: () => void;
	onshare?: () => void;
	onback: () => void;
	oncomment: () => void;
	oninsertdriveimage?: () => void;
	onmode: (mode: EditorMode) => void;
	onlayout: (layout: EditorLayout) => void;
	ontogglepanel: () => void;
	onzoom: (zoom: number) => void;
	onerror: (message: string) => void;
};

const MODE_ICONS: Record<EditorMode, IconComponent> = {
	editing: IconPencil,
	suggesting: IconChatText,
	viewing: IconEye
};

const LAYOUTS: { value: EditorLayout; label: string; icon: IconComponent }[] = [
	{ value: 'edit', label: 'Editor only', icon: IconSquare },
	{ value: 'split', label: 'Editor and preview', icon: IconColumns },
	{ value: 'preview', label: 'Preview only', icon: IconEye }
];

function fileMenu(context: EditorMenuContext): MenuEntry[] {
	const entries: MenuEntry[] = [];
	if (context.canEdit) {
		entries.push({ label: 'Save', icon: IconFloppyDisk, disabled: !context.isDirty, onselect: context.onsave });
	}
	if (context.onsavecopy) {
		entries.push({ label: 'Save as a copy', icon: IconCopySimple, onselect: context.onsavecopy });
	}
	if (context.onhistory) {
		entries.push({ label: 'Version history', icon: IconClockCounterClockwise, onselect: context.onhistory });
	}
	if (context.ondownload) {
		entries.push({ label: 'Download', icon: IconDownload, onselect: context.ondownload });
	}
	if (context.onshare) {
		entries.push({ label: 'Share', icon: IconShare, onselect: context.onshare });
	}
	if (context.backHref) {
		entries.push(MENU_SEPARATOR, { label: 'Back to folder', icon: IconArrowLeft, onselect: context.onback });
	}
	return entries;
}

function editMenu(context: EditorMenuContext): MenuEntry[] {
	const view = context.view;
	if (!view) return [];
	const options = { isMarkdown: context.isMarkdown, onerror: context.onerror };
	return [...historyEntries(view), MENU_SEPARATOR, ...clipboardEntries(view, options), MENU_SEPARATOR, findEntry(view)];
}

function insertMenu(context: EditorMenuContext): MenuEntry[] {
	const view = context.view;
	const entries: MenuEntry[] = [
		{ label: 'Comment', icon: IconChatText, disabled: !context.canStartComment, onselect: context.oncomment }
	];
	if (!view || !context.isMarkdown) return entries;

	const isLocked = view.state.readOnly;
	const insert = (label: string, icon: IconComponent, run: MarkdownCommand): MenuEntry => ({
		label,
		icon,
		disabled: isLocked,
		onselect: command(view, run)
	});
	entries.push(
		MENU_SEPARATOR,
		insert('Link', IconLink, insertLink),
		{
			label: 'Image from ZuluDrive',
			icon: IconImages,
			disabled: isLocked || !context.oninsertdriveimage,
			onselect: () => context.oninsertdriveimage?.()
		},
		insert('Image from a link', IconImage, insertImage),
		insert('Table', IconTable, insertTable(DEFAULT_TABLE_SIZE, DEFAULT_TABLE_SIZE)),
		insert('Code block', IconCodeBlock, insertCodeBlock),
		insert('Divider', IconDivider, insertHorizontalRule),
		MENU_SEPARATOR,
		insert('Inline math', IconFunction, toggleInlineMath),
		insert('Math block', IconSigma, insertDisplayMath)
	);
	if (!isLocked) {
		entries.push(MENU_SEPARATOR, ...formattingEntries(view).filter((entry) => entry !== MENU_SEPARATOR && entry.label !== 'Link'));
	}
	return entries;
}

function viewMenu(context: EditorMenuContext): MenuEntry[] {
	const entries: MenuEntry[] = context.modes.map((mode) => ({
		label: EDITOR_MODE_LABELS[mode],
		icon: MODE_ICONS[mode],
		checked: context.mode === mode,
		onselect: () => context.onmode(mode)
	}));
	if (context.isMarkdown) {
		entries.push(
			MENU_SEPARATOR,
			...LAYOUTS.map((layout) => ({
				label: layout.label,
				icon: layout.icon,
				checked: context.layout === layout.value,
				onselect: () => context.onlayout(layout.value)
			}))
		);
	}
	entries.push(
		MENU_SEPARATOR,
		{ label: 'Comments', icon: IconChats, checked: context.isPanelOpen, onselect: context.ontogglepanel },
		MENU_SEPARATOR,
		{ label: 'Zoom in', icon: IconMagnifyingGlassPlus, disabled: !canZoom(context.zoom, 1), onselect: () => context.onzoom(nextZoom(context.zoom, 1)) },
		{ label: 'Zoom out', icon: IconMagnifyingGlassMinus, disabled: !canZoom(context.zoom, -1), onselect: () => context.onzoom(nextZoom(context.zoom, -1)) },
		{ label: 'Actual size', icon: IconTextAa, disabled: context.zoom === DEFAULT_ZOOM, onselect: () => context.onzoom(DEFAULT_ZOOM) }
	);
	return entries;
}

export function editorMenus(context: EditorMenuContext): EditorMenu[] {
	return [
		{ label: 'File', entries: fileMenu(context) },
		{ label: 'Edit', entries: editMenu(context) },
		{ label: 'Insert', entries: insertMenu(context) },
		{ label: 'View', entries: viewMenu(context) }
	];
}
