<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { preview } from '$lib/stores/preview.svelte';
	import IconFolderPlus from '~icons/ph/folder-plus';
	import IconFolderUp from '~icons/ph/upload-simple';
	import IconUpload from '~icons/ph/file-arrow-up';
	import IconEmptyFolder from '~icons/ph/folder-open-duotone';
	import { IconCloudUpload as IconUploadCloud } from '$lib/icons/cloud';
	import { ApiError, errorMessage } from '$lib/api/client';
	import IconLockedFolder from '~icons/ph/lock-simple-duotone';
	import { locks } from '$lib/stores/locks.svelte';
	import {
		ROOT_ID,
		fetchAllChildren,
		fetchNodeDetails,
		type NodeDetails,
		type NodeView
	} from '$lib/api/nodes';
	import { isFileDrag } from '$lib/files/drag';
	import { uploadDroppedTransfer } from '$lib/files/drop-actions';
	import { treeFromFileList } from '$lib/files/dropped-files';
	import {
		copyItems,
		downloadItems,
		openItem,
		toggleStars,
		trashItems,
		uploadNewVersion
	} from '$lib/files/item-actions';
	import { ItemInteractions } from '$lib/files/item-interactions';
	import { handleItemKeydown } from '$lib/files/item-keyboard';
	import { buildItemMenu } from '$lib/files/item-menu';
	import { MENU_SEPARATOR, type MenuEntry } from '$lib/files/menu';
	import { Selection } from '$lib/files/selection.svelte';
	import { isHiddenName, sortItems } from '$lib/files/sort-items';
	import { preferences } from '$lib/stores/preferences.svelte';
	import { layout } from '$lib/stores/layout.svelte';
	import RecentFiles from './RecentFiles.svelte';
	import { sorting } from '$lib/stores/sorting.svelte';
	import { uploadTree } from '$lib/files/upload-tree';
	import { ANY_FOLDER, onFolderChanged } from '$lib/stores/file-events';
	import { storage } from '$lib/stores/storage.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import { uploads } from '$lib/stores/uploads.svelte';
	import { workspace } from '$lib/stores/workspace.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import ContextMenu from '$lib/components/ui/ContextMenu.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FolderToolbar from './FolderToolbar.svelte';
	import ItemDialogs, { type NameDialogState, type PickerState } from './ItemDialogs.svelte';
	import ItemsSkeleton from './ItemsSkeleton.svelte';
	import ItemsView from './ItemsView.svelte';
	import SelectionBar from './SelectionBar.svelte';
	import EncryptedFolderView from '$lib/components/encryption/EncryptedFolderView.svelte';

	const REFRESH_DELAY_MS = 300;

	type MenuState = { x: number; y: number; entries: MenuEntry[] };

	let { folderId }: { folderId: string } = $props();

	let details = $state<NodeDetails | null>(null);

	const pageTitle = $derived(
		folderId === ROOT_ID ? 'My Drive' : (details?.node?.name ?? details?.group?.name ?? 'Folder')
	);
	const pageDescription = $derived(
		details ? `Z://${details.path.map((crumb) => crumb.name).join('/')}` : 'Files and folders in your drive'
	);
	let items = $state<NodeView[]>([]);
	let filterText = $state('');
	const isEncrypted = $derived(Boolean(details?.encrypted_root_id));

	const showsRecentFiles = $derived(
		folderId === ROOT_ID && layout.viewMode === 'grid' && preferences.current.show_recent_files && !filterText.trim()
	);

	const visibleItems = $derived.by(() => {
		const needle = filterText.trim().toLowerCase();
		const shownItems = items.filter(
			(item) =>
				(preferences.current.show_hidden_files || !isHiddenName(item.name)) &&
				(!needle || item.name.toLowerCase().includes(needle))
		);
		return sortItems(shownItems, sorting.field, sorting.direction);
	});
	let isLoading = $state(true);
	let loadError = $state('');
	let isLockedFolder = $state(false);
	let isDraggingFiles = $state(false);
	let contextMenu = $state<MenuState | null>(null);
	let nameDialog = $state<NameDialogState | null>(null);
	let picker = $state<PickerState | null>(null);
	let versionTarget = $state<NodeView | null>(null);
	let shareTarget = $state<NodeView | null>(null);
	let organizeTarget = $state<NodeView | null>(null);
	let activityTarget = $state<NodeView | null>(null);
	let commentsTarget = $state<NodeView | null>(null);

	const previewActions = {
		onedit: (node: NodeView) => {
			preview.close();
			goto(`/edit/${node.id}`);
		},
		onshare: (node: NodeView) => {
			preview.close();
			shareTarget = node;
		},
		onversions: (node: NodeView) => {
			preview.close();
			versionTarget = node;
		}
	};
	let fileInput: HTMLInputElement | undefined = $state();
	let folderInput: HTMLInputElement | undefined = $state();

	const selection = new Selection();

	const canEdit = $derived(details?.can_edit ?? false);
	const selectedItems = $derived(items.filter((item) => selection.has(item.id)));

	const interactions = new ItemInteractions({
		getItems: () => visibleItems,
		getCanEdit: () => canEdit,
		selection,
		onopen: (item: NodeView) => openItem(item, visibleItems, previewActions),
		onitemmenu: openItemMenu
	});

	async function load(targetFolderId: string) {
		isLoading = true;
		loadError = '';
		isLockedFolder = false;
		try {
			const [nextDetails, nextItems] = await Promise.all([
				fetchNodeDetails(targetFolderId),
				fetchAllChildren(targetFolderId)
			]);
			if (targetFolderId !== folderId) {
				return;
			}
			details = nextDetails;
			items = nextItems;
			selection.retain(nextItems.map((item) => item.id));
			workspace.enterFolder(targetFolderId, nextDetails.can_edit);
		} catch (error) {
			isLockedFolder = error instanceof ApiError && error.code === 'node_locked';
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	async function unlockFolder() {
		const unlocked = await locks.open('unlock', {
			id: folderId,
			name: details?.node?.name ?? 'This folder',
			kind: 'folder'
		});
		if (unlocked) await load(folderId);
	}

	$effect(() => {
		const wantedId = page.url.searchParams.get('comments');
		const found = wantedId ? items.find((item) => item.id === wantedId) : undefined;
		if (!found) return;
		untrack(() => {
			commentsTarget = found;
			goto(page.url.pathname, { replaceState: true, keepFocus: true, noScroll: true });
		});
	});

	function refresh() {
		load(folderId);
		storage.refresh();
	}

	$effect(() => {
		const targetFolderId = folderId;
		untrack(() => {
			selection.clear();
			items = [];
			details = null;
			load(targetFolderId);
		});
	});

	$effect(() => {
		storage.showGroup(details?.group ?? null);
	});

	onMount(() => {
		let refreshTimer: ReturnType<typeof setTimeout> | undefined;
		const unsubscribe = onFolderChanged((changedFolderId) => {
			if (changedFolderId !== folderId && changedFolderId !== ANY_FOLDER) {
				return;
			}
			clearTimeout(refreshTimer);
			refreshTimer = setTimeout(refresh, REFRESH_DELAY_MS);
		});

		return () => {
			clearTimeout(refreshTimer);
			unsubscribe();
			workspace.leaveFolder();
			storage.showGroup(null);
		};
	});

	function trashSelected() {
		const nodeIds = [...selection.ids];
		selection.clear();
		trashItems(nodeIds);
	}

	function openPicker(mode: PickerState['mode']) {
		picker = { mode, nodeIds: [...selection.ids] };
	}

	function openItemMenu(x: number, y: number, item: NodeView, index: number) {
		selection.ensureSelected(item.id, index);
		const entries = buildItemMenu(selectedItems, canEdit, {
			onopen: (item: NodeView) => openItem(item, visibleItems, previewActions),
			ondownload: () => downloadItems(selectedItems),
			onstar: () => toggleStars(selectedItems),
			onrename: (node) => (nameDialog = { mode: 'rename', node }),
			onmove: () => openPicker('move'),
			oncopy: () => openPicker('copy'),
			onduplicate: () => copyItems([...selection.ids], folderId),
			onversions: (node) => (versionTarget = node),
			onshare: (node) => (shareTarget = node),
			onorganize: (node) => (organizeTarget = node),
			onactivity: (node) => (activityTarget = node),
			oncomments: (node) => (commentsTarget = node),
			onedit: (node) => goto(`/edit/${node.id}`),
			onnewversion: uploadNewVersion,
			ontrash: trashSelected
		});
		contextMenu = { x, y, entries };
	}

	function openBackgroundMenu(event: MouseEvent) {
		event.preventDefault();
		selection.clear();
		if (!canEdit) {
			return;
		}
		contextMenu = {
			x: event.clientX,
			y: event.clientY,
			entries: [
				{ label: 'New folder', icon: IconFolderPlus, onselect: () => (nameDialog = { mode: 'create', parentId: folderId }) },
				MENU_SEPARATOR,
				{ label: 'Upload files', icon: IconUpload, onselect: () => fileInput?.click() },
				{ label: 'Upload folder', icon: IconFolderUp, onselect: () => folderInput?.click() }
			]
		};
	}

	function handleKeydown(event: KeyboardEvent) {
		handleItemKeydown(event, {
			items: visibleItems,
			selection,
			canEdit,
			onopen: (item: NodeView) => openItem(item, visibleItems, previewActions),
			onrename: (node) => (nameDialog = { mode: 'rename', node }),
			ontrash: trashSelected
		});
	}

	async function handleInputFiles(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		if (input.files && input.files.length > 0) {
			try {
				await uploadTree(treeFromFileList(input.files), folderId);
			} catch (error) {
				toasts.show(error instanceof Error ? error.message : errorMessage(error), 'error');
			}
		}
		input.value = '';
	}

	function handlePaste(event: ClipboardEvent) {
		const target = event.target as HTMLElement | null;
		const isTyping = target?.closest('input, textarea, [contenteditable="true"]');
		const files = [...(event.clipboardData?.files ?? [])];
		if (isTyping || !canEdit || isEncrypted || files.length === 0) {
			return;
		}
		event.preventDefault();
		uploads.add(files, folderId);
	}

	function handleDragOver(event: DragEvent) {
		if (canEdit && isFileDrag(event)) {
			event.preventDefault();
			isDraggingFiles = true;
		}
	}

	function handleDragLeave(event: DragEvent) {
		const container = event.currentTarget as HTMLElement;
		if (!container.contains(event.relatedTarget as Node | null)) {
			isDraggingFiles = false;
		}
	}

	function handleDrop(event: DragEvent) {
		isDraggingFiles = false;
		if (!canEdit || !isFileDrag(event) || !event.dataTransfer) {
			return;
		}
		event.preventDefault();
		uploadDroppedTransfer(event.dataTransfer, folderId);
	}
	import PageHead from '$lib/components/PageHead.svelte';
</script>

<PageHead title={pageTitle} description={pageDescription} />

<svelte:window onpaste={handlePaste} />

{#if details && isEncrypted}
	<EncryptedFolderView {details} {folderId} />
{:else}
<section
	class="relative flex h-full flex-col"
	aria-label="Folder contents"
	ondragover={handleDragOver}
	ondragleave={handleDragLeave}
	ondrop={handleDrop}
>
	<FolderToolbar
		path={details?.path ?? []}
		currentFolder={details?.node ?? null}
		{canEdit}
		isLoading={details === null && folderId !== ROOT_ID && !loadError}
		bind:filterText
		group={details?.group ?? null}
	/>

	{#if selection.size > 0}
		<SelectionBar
			count={selection.size}
			{canEdit}
			ondownload={() => downloadItems(selectedItems)}
			onmove={() => openPicker('move')}
			ontrash={trashSelected}
			onclear={() => selection.clear()}
		/>
	{/if}

	<div class="min-h-0 flex-1">
		{#if isLockedFolder}
			<EmptyState icon={IconLockedFolder} title="This folder is password protected" description="Enter the password to see what is inside">
				{#snippet actions()}
					<Button variant="primary" onclick={unlockFolder}>Unlock</Button>
				{/snippet}
			</EmptyState>
		{:else if loadError}
			<div class="px-3 sm:px-6"><FormError message={loadError} /></div>
		{:else if isLoading && items.length === 0}
			<ItemsSkeleton />
		{:else if items.length === 0}
			<EmptyState
				icon={IconEmptyFolder}
				title="Drop files here"
				description={canEdit ? 'Or use the New button to create folders and upload files' : 'This folder is empty'}
				oncontextmenu={openBackgroundMenu}
			>
				{#snippet actions()}
					{#if canEdit}
						<Button onclick={() => (nameDialog = { mode: 'create', parentId: folderId })}>
							<IconFolderPlus class="size-4" />
							New folder
						</Button>
						<Button variant="primary" onclick={() => fileInput?.click()}>
							<IconUpload class="size-4" />
							Upload files
						</Button>
					{/if}
				{/snippet}
			</EmptyState>
		{:else}
			<ItemsView
				items={visibleItems}
				{selection}
				{interactions}
				onkeydown={handleKeydown}
				onbackgroundcontextmenu={openBackgroundMenu}
			>
				{#snippet header()}
					{#if showsRecentFiles}
						<RecentFiles />
					{/if}
				{/snippet}
			</ItemsView>
		{/if}
	</div>

	{#if isDraggingFiles}
		<div
			class="pointer-events-none absolute inset-3 flex flex-col items-center justify-center gap-2 rounded-md border-2 border-dashed border-accent bg-accent-soft/80"
		>
			<IconUploadCloud class="size-8 text-accent" />
			<p class="font-medium text-accent">Drop to upload</p>
		</div>
	{/if}

	<input bind:this={fileInput} type="file" multiple class="hidden" onchange={handleInputFiles} />
	<input bind:this={folderInput} type="file" webkitdirectory class="hidden" onchange={handleInputFiles} />
</section>
{/if}

{#if contextMenu}
	<ContextMenu
		x={contextMenu.x}
		y={contextMenu.y}
		entries={contextMenu.entries}
		onclose={() => (contextMenu = null)}
	/>
{/if}

<ItemDialogs
	{nameDialog}
	{picker}
	onclosename={() => (nameDialog = null)}
	onclosepicker={() => (picker = null)}
	{versionTarget}
	{canEdit}
	oncloseversions={() => (versionTarget = null)}
	{shareTarget}
	onclosesharing={() => (shareTarget = null)}
	{organizeTarget}
	oncloseorganize={() => (organizeTarget = null)}
	{activityTarget}
	oncloseactivity={() => (activityTarget = null)}
	{commentsTarget}
	onclosecomments={() => (commentsTarget = null)}
/>
