<script lang="ts">
	import IconFolderPlus from '~icons/ph/folder-plus';
	import IconFolderUp from '~icons/ph/upload-simple';
	import IconPlus from '~icons/ph/plus-bold';
	import IconUpload from '~icons/ph/file-arrow-up';
	import IconFileText from '~icons/ph/file-text';
	import IconMarkdown from '~icons/ph/markdown-logo';
	import IconDocument from '~icons/ph/file-doc';
	import IconSpreadsheet from '~icons/ph/file-xls';
	import IconPresentation from '~icons/ph/file-ppt';
	import IconDrawing from '~icons/ph/pencil-circle';
	import IconEncryptedFolder from '~icons/ph/shield-check';
	import { EMPTY_DRAWING, drawingHref } from '$lib/drawing/scene';
	import { createBlankOfficeFile, officeEditorHref, type BlankKind } from '$lib/api/office';
	import { site } from '$lib/stores/site.svelte';
	import { goto } from '$app/navigation';
	import { errorMessage } from '$lib/api/client';
	import { createTextFile } from '$lib/api/editing';
	import { createFolder } from '$lib/api/nodes';
	import { treeFromFileList } from '$lib/files/dropped-files';
	import { MENU_SEPARATOR, type MenuEntry } from '$lib/files/menu';
	import { uploadTree } from '$lib/files/upload-tree';
	import { notifyFolderChanged } from '$lib/stores/file-events';
	import { toasts } from '$lib/stores/toasts.svelte';
	import { workspace } from '$lib/stores/workspace.svelte';
	import NameDialog from '$lib/components/files/NameDialog.svelte';
	import CreateEncryptedFolderDialog from '$lib/components/encryption/CreateEncryptedFolderDialog.svelte';
	import ContextMenu from '$lib/components/ui/ContextMenu.svelte';

	type Props = {
		variant?: 'sidebar' | 'floating';
		collapsedOnDesktop?: boolean;
	};

	let { variant = 'sidebar', collapsedOnDesktop = false }: Props = $props();

	let menuPosition = $state<{ x: number; y: number } | null>(null);
	let isNameDialogOpen = $state(false);
	let isEncryptedDialogOpen = $state(false);
	let fileInput: HTMLInputElement | undefined = $state();
	let folderInput: HTMLInputElement | undefined = $state();

	const entries: MenuEntry[] = [
		{ label: 'New folder', icon: IconFolderPlus, onselect: () => (isNameDialogOpen = true) },
		{ label: 'Encrypted folder', icon: IconEncryptedFolder, onselect: () => (isEncryptedDialogOpen = true) },
		MENU_SEPARATOR,
		{ label: 'Document', icon: IconDocument, onselect: () => createOfficeFile('document') },
		{ label: 'Spreadsheet', icon: IconSpreadsheet, onselect: () => createOfficeFile('spreadsheet') },
		{ label: 'Presentation', icon: IconPresentation, onselect: () => createOfficeFile('presentation') },
		{ label: 'Drawing', icon: IconDrawing, onselect: createDrawing },
		{ label: 'Text file', icon: IconFileText, onselect: () => createAndEdit('Untitled.txt') },
		{ label: 'Markdown file', icon: IconMarkdown, onselect: () => createAndEdit('Untitled.md', '# Untitled\n\n') },
		MENU_SEPARATOR,
		{ label: 'Upload files', icon: IconUpload, onselect: () => fileInput?.click() },
		{ label: 'Upload folder', icon: IconFolderUp, onselect: () => folderInput?.click() }
	];

	async function createAndEdit(name: string, text = '') {
		menuPosition = null;
		try {
			const created = await createTextFile(workspace.currentFolderId, name, text);
			notifyFolderChanged(workspace.currentFolderId);
			await goto(`/edit/${created.id}`);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	async function createDrawing() {
		menuPosition = null;
		try {
			const created = await createTextFile(workspace.currentFolderId, 'Untitled drawing.excalidraw', EMPTY_DRAWING);
			notifyFolderChanged(workspace.currentFolderId);
			await goto(drawingHref(created.id));
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	async function createOfficeFile(kind: BlankKind) {
		menuPosition = null;
		try {
			const created = await createBlankOfficeFile(workspace.currentFolderId, kind);
			notifyFolderChanged(workspace.currentFolderId);
			if (site.officeEditingAvailable) {
				await goto(officeEditorHref(created.id));
			} else {
				toasts.show(`Created ${created.name}`);
			}
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	function openMenu(event: MouseEvent) {
		const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
		menuPosition =
			variant === 'floating'
				? { x: bounds.right - 208, y: bounds.top - 372 }
				: { x: bounds.left, y: bounds.bottom + 6 };
	}

	async function submitFolderName(name: string) {
		await createFolder(workspace.currentFolderId, name);
		notifyFolderChanged(workspace.currentFolderId);
	}

	async function handleInputFiles(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const files = input.files;
		const targetFolderId = workspace.currentFolderId;
		if (files && files.length > 0) {
			try {
				await uploadTree(treeFromFileList(files), targetFolderId);
			} catch (error) {
				toasts.show(error instanceof Error ? error.message : 'Upload failed', 'error');
			}
		}
		input.value = '';
	}
</script>

{#if variant === 'floating'}
	<button
		type="button"
		class="fixed right-4 bottom-4 z-20 flex size-12 items-center justify-center rounded-md bg-accent text-accent-foreground shadow-menu hover:bg-accent-hover disabled:opacity-50 md:hidden"
		aria-label="New"
		disabled={!workspace.canEditCurrentFolder}
		onclick={openMenu}
	>
		<IconPlus class="size-5" />
	</button>
{:else}
	<button
		type="button"
		class="flex h-9 w-full items-center gap-2 rounded-md border border-line bg-surface px-3 font-medium text-ink shadow-menu hover:bg-subtle disabled:opacity-50 {collapsedOnDesktop
			? 'md:w-9 md:justify-center md:px-0'
			: ''}"
		aria-label="New"
		title="New"
		disabled={!workspace.canEditCurrentFolder}
		onclick={openMenu}
	>
		<IconPlus class="size-4 shrink-0 text-accent" />
		<span class={collapsedOnDesktop ? 'md:hidden' : ''}>New</span>
	</button>
{/if}

{#if menuPosition}
	<ContextMenu
		x={menuPosition.x}
		y={menuPosition.y}
		{entries}
		onclose={() => (menuPosition = null)}
	/>
{/if}

<NameDialog
	open={isNameDialogOpen}
	title="New folder"
	submitLabel="Create"
	initialValue="New folder"
	onsubmit={submitFolderName}
	onclose={() => (isNameDialogOpen = false)}
/>

<CreateEncryptedFolderDialog
	open={isEncryptedDialogOpen}
	parentId={workspace.currentFolderId}
	onclose={() => (isEncryptedDialogOpen = false)}
/>

<input bind:this={fileInput} type="file" multiple class="hidden" onchange={handleInputFiles} />
<input bind:this={folderInput} type="file" webkitdirectory class="hidden" onchange={handleInputFiles} />
