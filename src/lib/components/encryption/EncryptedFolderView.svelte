<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import IconDownload from '~icons/ph/download-simple';
	import IconFolderPlus from '~icons/ph/folder-plus';
	import IconKey from '~icons/ph/key';
	import IconLock from '~icons/ph/lock-simple';
	import IconPencil from '~icons/ph/pencil-simple';
	import IconShield from '~icons/ph/shield-check';
	import IconTrash from '~icons/ph/trash';
	import IconUpload from '~icons/ph/file-arrow-up';
	import { errorMessage } from '$lib/api/client';
	import { fetchAllChildren, folderHref, trashNode, type NodeDetails, type NodeView } from '$lib/api/nodes';
	import { decryptName } from '$lib/encryption/crypto';
	import { decryptItems } from '$lib/encryption/encrypted-items';
	import {
		createEncryptedSubfolder,
		decryptedPreviewSource,
		fetchDecrypted,
		renameEncrypted,
		saveBlob,
		uploadEncrypted
	} from '$lib/encryption/encrypted-actions';
	import { folderKeys } from '$lib/encryption/folder-keys.svelte';
	import { formatBytes, formatDateTime } from '$lib/format';
	import { onFolderChanged } from '$lib/stores/file-events';
	import { preview } from '$lib/stores/preview.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import FileIcon from '$lib/components/files/FileIcon.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import ChangeFolderPasswordDialog from './ChangeFolderPasswordDialog.svelte';
	import EncryptedNameDialog from './EncryptedNameDialog.svelte';
	import UnlockEncryptedFolder from './UnlockEncryptedFolder.svelte';

	let { details, folderId }: { details: NodeDetails; folderId: string } = $props();

	const REFRESH_DELAY_MS = 300;

	type Crumb = { id: string; name: string };

	let items = $state<NodeView[]>([]);
	let crumbs = $state<Crumb[]>([]);
	let isLoading = $state(true);
	let busyItemId = $state<string | null>(null);
	let isDragging = $state(false);
	let isNewFolderOpen = $state(false);
	let renameTarget = $state<NodeView | null>(null);
	let isPasswordDialogOpen = $state(false);
	let fileInput: HTMLInputElement | undefined = $state();
	const previewUrls = new Map<string, string>();

	const rootId = $derived(details.encrypted_root_id ?? folderId);
	const folderKey = $derived(folderKeys.get(rootId));
	const canEdit = $derived(details.can_edit);
	const rootName = $derived(
		rootId === folderId ? (details.node?.name ?? 'This folder') : (details.path.find((crumb) => crumb.id === rootId)?.name ?? 'Encrypted folder')
	);
	const sortedItems = $derived(
		[...items].sort((first, second) =>
			first.kind === second.kind ? first.name.localeCompare(second.name) : first.kind === 'folder' ? -1 : 1
		)
	);

	async function decryptCrumbs(key: CryptoKey) {
		const insideRoot = [...details.path, ...(details.node ? [{ id: details.node.id, name: details.node.name }] : [])];
		const rootIndex = insideRoot.findIndex((crumb) => crumb.id === rootId);
		const chain = rootIndex === -1 ? insideRoot : insideRoot.slice(rootIndex);
		crumbs = await Promise.all(
			chain.map(async (crumb) => ({
				id: crumb.id,
				name: crumb.id === rootId ? crumb.name : ((await decryptName(key, crumb.name)) ?? 'Folder')
			}))
		);
	}

	async function load() {
		const key = folderKey;
		if (!key) return;
		isLoading = true;
		try {
			const [children] = await Promise.all([fetchAllChildren(folderId), decryptCrumbs(key)]);
			items = await decryptItems(key, children);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isLoading = false;
		}
	}

	$effect(() => {
		if (folderKey) load();
	});

	onMount(() => {
		let refreshTimer: ReturnType<typeof setTimeout> | undefined;
		const stopListening = onFolderChanged((changedFolderId) => {
			if (changedFolderId !== folderId) return;
			clearTimeout(refreshTimer);
			refreshTimer = setTimeout(load, REFRESH_DELAY_MS);
		});
		return () => {
			clearTimeout(refreshTimer);
			stopListening();
			previewUrls.forEach((url) => URL.revokeObjectURL(url));
		};
	});

	async function upload(files: File[]) {
		if (!folderKey || files.length === 0) return;
		try {
			await uploadEncrypted(folderKey, files, folderId);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	function handleInputFiles(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		upload([...(input.files ?? [])]);
		input.value = '';
	}

	function handleDrop(event: DragEvent) {
		isDragging = false;
		if (!canEdit || !event.dataTransfer) return;
		event.preventDefault();
		upload([...event.dataTransfer.files]);
	}

	async function open(item: NodeView) {
		if (item.kind === 'folder') {
			await goto(folderHref(item.id));
			return;
		}
		if (!folderKey) return;
		busyItemId = item.id;
		try {
			const decrypted = await fetchDecrypted(folderKey, item);
			const existing = previewUrls.get(item.id);
			if (existing) URL.revokeObjectURL(existing);
			previewUrls.set(item.id, URL.createObjectURL(decrypted));
			preview.open(item, [item], decryptedPreviewSource(previewUrls));
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			busyItemId = null;
		}
	}

	async function download(item: NodeView) {
		if (!folderKey) return;
		busyItemId = item.id;
		try {
			saveBlob(await fetchDecrypted(folderKey, item), item.name);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			busyItemId = null;
		}
	}

	async function moveToTrash(item: NodeView) {
		try {
			await trashNode(item.id);
			items = items.filter((existing) => existing.id !== item.id);
			toasts.show(`Moved ${item.name} to the trash`);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	function lockFolder() {
		folderKeys.lock(rootId);
		items = [];
	}

	const actionClass = 'rounded-md p-1.5 text-ink-muted hover:bg-subtle hover:text-ink disabled:opacity-40';
</script>

{#if !folderKey}
	<UnlockEncryptedFolder {rootId} folderName={rootName} />
{:else}
	<section
		class="relative flex h-full flex-col"
		aria-label="Encrypted folder contents"
		ondragover={(event) => {
			if (canEdit) {
				event.preventDefault();
				isDragging = true;
			}
		}}
		ondragleave={() => (isDragging = false)}
		ondrop={handleDrop}
	>
		<header class="flex flex-wrap items-center gap-2 px-3 py-2 sm:px-6">
			<IconShield class="size-5 shrink-0 text-accent" />
			<nav class="flex min-w-0 flex-1 items-center gap-1 text-[14px]" aria-label="Folder path">
				{#each crumbs as crumb, index (crumb.id)}
					{#if index > 0}<span class="text-ink-faint">/</span>{/if}
					{#if crumb.id === folderId}
						<span class="truncate font-semibold">{crumb.name}</span>
					{:else}
						<a href={folderHref(crumb.id)} class="truncate text-ink-muted hover:text-ink hover:underline">{crumb.name}</a>
					{/if}
				{/each}
			</nav>
			{#if canEdit}
				<Button onclick={() => (isNewFolderOpen = true)}>
					<IconFolderPlus class="size-4" />
					<span class="hidden sm:inline">New folder</span>
				</Button>
				<Button variant="primary" onclick={() => fileInput?.click()}>
					<IconUpload class="size-4" />
					<span class="hidden sm:inline">Upload</span>
				</Button>
			{/if}
			<button type="button" class={actionClass} title="Change folder password" aria-label="Change folder password" onclick={() => (isPasswordDialogOpen = true)}>
				<IconKey class="size-4" />
			</button>
			<button type="button" class={actionClass} title="Lock now" aria-label="Lock now" onclick={lockFolder}>
				<IconLock class="size-4" />
			</button>
		</header>

		<div class="min-h-0 flex-1 overflow-y-auto px-3 pb-3 sm:px-6">
			{#if isLoading && items.length === 0}
				<div class="space-y-2"><Skeleton class="h-9 w-full" /><Skeleton class="h-9 w-full" /></div>
			{:else if items.length === 0}
				<EmptyState icon={IconShield} title="This encrypted folder is empty" description="Drop files here or use Upload. They are encrypted before they leave this browser." />
			{:else}
				<ul class="divide-y divide-line rounded-md border border-line bg-surface">
					{#each sortedItems as item (item.id)}
						<li class="flex items-center gap-2.5 px-3 py-2">
							<FileIcon category={item.kind === 'folder' ? 'folder' : item.category} class="size-5 shrink-0" />
							<button
								type="button"
								class="min-w-0 flex-1 truncate text-left text-[13px] hover:underline disabled:opacity-60"
								disabled={busyItemId === item.id}
								onclick={() => open(item)}
							>
								{busyItemId === item.id ? `Decrypting ${item.name}...` : item.name}
							</button>
							<span class="hidden w-20 text-right font-mono text-[11px] text-ink-faint sm:block">
								{item.kind === 'file' ? formatBytes(item.size_bytes) : ''}
							</span>
							<span class="hidden w-36 text-right text-[11px] text-ink-faint md:block">{formatDateTime(item.updated_at)}</span>
							{#if item.kind === 'file'}
								<button type="button" class={actionClass} title="Download" aria-label="Download {item.name}" disabled={busyItemId === item.id} onclick={() => download(item)}>
									<IconDownload class="size-4" />
								</button>
							{/if}
							{#if canEdit}
								<button type="button" class={actionClass} title="Rename" aria-label="Rename {item.name}" onclick={() => (renameTarget = item)}>
									<IconPencil class="size-4" />
								</button>
								<button type="button" class={actionClass} title="Move to trash" aria-label="Move {item.name} to the trash" onclick={() => moveToTrash(item)}>
									<IconTrash class="size-4" />
								</button>
							{/if}
						</li>
					{/each}
				</ul>
			{/if}
		</div>

		{#if isDragging}
			<div class="pointer-events-none absolute inset-3 flex items-center justify-center rounded-md border-2 border-dashed border-accent bg-accent-soft/80">
				<p class="font-medium text-accent">Drop to encrypt and upload</p>
			</div>
		{/if}

		<input bind:this={fileInput} type="file" multiple class="hidden" onchange={handleInputFiles} />
	</section>

	<EncryptedNameDialog
		open={isNewFolderOpen}
		title="New folder"
		submitLabel="Create"
		onsubmit={async (name) => {
			if (folderKey) await createEncryptedSubfolder(folderKey, folderId, name);
			await load();
		}}
		onclose={() => (isNewFolderOpen = false)}
	/>
	<EncryptedNameDialog
		open={renameTarget !== null}
		title="Rename"
		initialName={renameTarget?.name ?? ''}
		submitLabel="Rename"
		onsubmit={async (name) => {
			if (folderKey && renameTarget) await renameEncrypted(folderKey, renameTarget, name);
			await load();
		}}
		onclose={() => (renameTarget = null)}
	/>
	<ChangeFolderPasswordDialog open={isPasswordDialogOpen} {rootId} onclose={() => (isPasswordDialogOpen = false)} />
{/if}
