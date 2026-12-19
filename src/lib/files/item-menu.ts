import IconCopy from '~icons/ph/copy';
import IconCopyPlus from '~icons/ph/copy-simple';
import IconDownload from '~icons/ph/download-simple';
import IconFolderInput from '~icons/ph/folders';
import IconFolderOpen from '~icons/ph/folder-open';
import IconFolderSearch from '~icons/ph/arrow-square-out';
import IconPencil from '~icons/ph/pencil-simple';
import IconShare from '~icons/ph/link-simple';
import IconStar from '~icons/ph/star';
import IconStarOff from '~icons/ph/star-half';
import IconActivity from '~icons/ph/pulse';
import IconComments from '~icons/ph/chat-circle-text';
import IconEdit from '~icons/ph/pencil-line';
import IconOffice from '~icons/ph/file-doc';
import IconSuggest from '~icons/ph/note-pencil';
import IconTag from '~icons/ph/tag';
import IconTrash from '~icons/ph/trash';
import IconUploadVersion from '~icons/ph/upload-simple';
import IconVersions from '~icons/ph/clock-counter-clockwise';
import IconLock from '~icons/ph/lock-simple';
import IconLockKey from '~icons/ph/lock-key';
import IconLockOpen from '~icons/ph/lock-simple-open';
import { goto } from '$app/navigation';
import type { NodeView } from '$lib/api/nodes';
import { canSuggestIn, isOfficeFile, officeEditorHref } from '$lib/api/office';
import { locks } from '$lib/stores/locks.svelte';
import { site } from '$lib/stores/site.svelte';
import { isEditable } from './editor-setup';
import { MENU_SEPARATOR, type MenuEntry } from './menu';

export type ItemMenuHandlers = {
	onopen: (item: NodeView) => void;
	ondownload: () => void;
	onstar: () => void;
	onrename: (item: NodeView) => void;
	onmove: () => void;
	oncopy: () => void;
	onduplicate?: () => void;
	onshowlocation?: (item: NodeView) => void;
	onversions?: (item: NodeView) => void;
	onshare?: (item: NodeView) => void;
	onnewversion?: (item: NodeView) => void;
	onorganize?: (item: NodeView) => void;
	onactivity?: (item: NodeView) => void;
	oncomments?: (item: NodeView) => void;
	onedit?: (item: NodeView) => void;
	ontrash: () => void;
};

function lockEntries(item: NodeView): MenuEntry[] {
	if (!item.is_locked) {
		return [{ label: 'Password protect...', icon: IconLock, onselect: () => locks.open('set', item) }];
	}
	const entries: MenuEntry[] = [
		{ label: 'Change password...', icon: IconLockKey, onselect: () => locks.open('change', item) },
		{ label: 'Remove password...', icon: IconLockOpen, onselect: () => locks.open('remove', item) }
	];
	if (locks.isUnlocked(item.id)) {
		entries.push({ label: 'Lock now', icon: IconLock, onselect: () => locks.lockNow(item.id) });
	}
	return entries;
}

export function buildItemMenu(selected: NodeView[], canEdit: boolean, handlers: ItemMenuHandlers): MenuEntry[] {
	const singleItem = selected.length === 1 ? selected[0] : null;
	const allStarred = selected.length > 0 && selected.every((item) => item.is_starred);
	const entries: MenuEntry[] = [];

	if (singleItem) {
		entries.push({ label: 'Open', icon: IconFolderOpen, onselect: () => handlers.onopen(singleItem) });
	}
	if (singleItem && handlers.onedit && isEditable(singleItem)) {
		const openEditor = handlers.onedit;
		entries.push({ label: 'Edit', icon: IconEdit, onselect: () => openEditor(singleItem), disabled: !canEdit });
	}
	if (singleItem && singleItem.kind === 'file' && handlers.onedit && site.officeEditingAvailable && isOfficeFile(singleItem.name)) {
		const officeHref = officeEditorHref(singleItem.id);
		entries.push({ label: 'Open in office editor', icon: IconOffice, onselect: () => goto(officeHref) });
		if (canEdit && canSuggestIn(singleItem.name)) {
			const suggestHref = officeEditorHref(singleItem.id, 'suggest');
			entries.push({ label: 'Suggest changes', icon: IconSuggest, onselect: () => goto(suggestHref) });
		}
	}
	if (singleItem && handlers.onshare) {
		const openShare = handlers.onshare;
		entries.push({
			label: 'Share...',
			icon: IconShare,
			onselect: () => openShare(singleItem),
			disabled: !canEdit
		});
	}
	entries.push(
		{ label: 'Download', icon: IconDownload, onselect: handlers.ondownload },
		{
			label: allStarred ? 'Remove from Starred' : 'Add to Starred',
			icon: allStarred ? IconStarOff : IconStar,
			onselect: handlers.onstar
		},
		MENU_SEPARATOR,
		{
			label: 'Rename',
			icon: IconPencil,
			onselect: () => singleItem && handlers.onrename(singleItem),
			disabled: !singleItem || !canEdit
		},
		{ label: 'Move to...', icon: IconFolderInput, onselect: handlers.onmove, disabled: !canEdit },
		{ label: 'Copy to...', icon: IconCopy, onselect: handlers.oncopy }
	);

	if (singleItem && handlers.onorganize) {
		const organize = handlers.onorganize;
		entries.push({
			label: singleItem.kind === 'folder' ? 'Color and tags...' : 'Tags...',
			icon: IconTag,
			onselect: () => organize(singleItem)
		});
	}
	if (singleItem && handlers.oncomments) {
		const showComments = handlers.oncomments;
		entries.push({ label: 'Comments', icon: IconComments, onselect: () => showComments(singleItem) });
	}
	if (singleItem && handlers.onactivity) {
		const showActivity = handlers.onactivity;
		entries.push({ label: 'Activity', icon: IconActivity, onselect: () => showActivity(singleItem) });
	}
	if (handlers.onduplicate) {
		entries.push({ label: 'Duplicate', icon: IconCopyPlus, onselect: handlers.onduplicate, disabled: !canEdit });
	}
	if (singleItem?.kind === 'file' && handlers.onversions) {
		const openVersions = handlers.onversions;
		entries.push(MENU_SEPARATOR, {
			label: 'Version history',
			icon: IconVersions,
			onselect: () => openVersions(singleItem)
		});
		if (handlers.onnewversion) {
			const uploadVersion = handlers.onnewversion;
			entries.push({
				label: 'Upload new version',
				icon: IconUploadVersion,
				onselect: () => uploadVersion(singleItem),
				disabled: !canEdit
			});
		}
	}
	if (singleItem && canEdit) {
		entries.push(MENU_SEPARATOR, ...lockEntries(singleItem));
	}
	if (handlers.onshowlocation && singleItem) {
		const showLocation = handlers.onshowlocation;
		entries.push({ label: 'Show location', icon: IconFolderSearch, onselect: () => showLocation(singleItem) });
	}

	entries.push(MENU_SEPARATOR, {
		label: 'Move to trash',
		icon: IconTrash,
		onselect: handlers.ontrash,
		danger: true,
		disabled: !canEdit
	});

	return entries;
}
