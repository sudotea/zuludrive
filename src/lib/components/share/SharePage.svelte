<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import IconDownload from '~icons/ph/download-simple';
	import IconSearch from '~icons/ph/magnifying-glass';
	import IconEmpty from '~icons/ph/folder-open-duotone';
	import IconLinkBreak from '~icons/ph/link-break-duotone';
	import IconUpload from '~icons/ph/upload-simple';
	import { IconCloudUpload as IconUploadCloud } from '$lib/icons/cloud';
	import { ApiError, errorMessage } from '$lib/api/client';
	import type { NodeView } from '$lib/api/nodes';
	import {
		LINK_TYPE_LABELS,
		fetchShareInfo,
		fetchSharedFolder,
		sharedArchiveUrl,
		sharedFileUrl,
		type ShareInfo,
		type SharedFolder
	} from '$lib/api/shares';
	import { isFileDrag } from '$lib/files/drag';
	import { isEditable } from '$lib/files/editor-setup';
	import { formatBytes, formatDateTime } from '$lib/format';
	import { onFolderChanged } from '$lib/stores/file-events';
	import { uploads } from '$lib/stores/uploads.svelte';
	import FileIcon from '$lib/components/files/FileIcon.svelte';
	import ItemsSkeleton from '$lib/components/files/ItemsSkeleton.svelte';
	import UploadPanel from '$lib/components/files/UploadPanel.svelte';
	import Logo from '$lib/components/Logo.svelte';
	import ThemeToggle from '$lib/components/ThemeToggle.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';
	import Toaster from '$lib/components/ui/Toaster.svelte';
	import PasswordGate from './PasswordGate.svelte';
	import SharedEditor from './SharedEditor.svelte';
	import SharedItemList from './SharedItemList.svelte';
	import SharedSearch from './SharedSearch.svelte';
	import UploadDetailsBar from './UploadDetailsBar.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import PreviewViewer from '$lib/components/preview/PreviewViewer.svelte';
	import { sharedLinkSource } from '$lib/files/preview-sources';
	import { preview } from '$lib/stores/preview.svelte';

	type PageState = 'loading' | 'password' | 'ready' | 'error';

	let { token }: { token: string } = $props();

	let pageState = $state<PageState>('loading');
	let pageError = $state('');
	let info = $state<ShareInfo | null>(null);
	let folder = $state<SharedFolder | null>(null);
	let currentFolderId = $state('root');
	let isFolderLoading = $state(false);
	let isDraggingFiles = $state(false);
	let fileInput: HTMLInputElement | undefined = $state();
	let uploaderName = $state('');
	let uploadDetails: UploadDetailsBar | undefined = $state();
	let searchText = $state('');

	const permissions = $derived(info?.permissions);
	const root = $derived(info?.root ?? null);
	const isFolderShare = $derived(root?.kind === 'folder');
	const canSearch = $derived(isFolderShare && !!permissions?.can_browse);
	const isSearching = $derived(canSearch && searchText.trim().length > 0);
	const opensInEditor = $derived(pageState === 'ready' && !!root && !!permissions?.can_comment && isEditable(root));

	async function loadInfo() {
		pageState = 'loading';
		try {
			info = await fetchShareInfo(token);
			pageState = 'ready';
			if (info.root.kind === 'folder') {
				await openFolder('root');
			}
		} catch (error) {
			if (error instanceof ApiError && error.code === 'password_required') {
				pageState = 'password';
				return;
			}
			pageError =
				error instanceof ApiError && error.status === 404
					? 'This link does not exist or was removed.'
					: errorMessage(error);
			pageState = 'error';
		}
	}

	async function openFolder(folderId: string) {
		isFolderLoading = true;
		try {
			folder = await fetchSharedFolder(token, folderId);
			currentFolderId = folderId;
		} catch (error) {
			pageError = errorMessage(error);
		} finally {
			isFolderLoading = false;
		}
	}

	$effect(() => {
		if (token) {
			untrack(loadInfo);
		}
	});

	onMount(() =>
		onFolderChanged(() => {
			if (isFolderShare) {
				openFolder(currentFolderId);
			}
		})
	);

	function uploadFiles(files: File[]) {
		const targetFolderId = folder?.folder.id ?? 'root';
		if (files.length === 0 || !permissions?.can_upload || !info) {
			return;
		}
		const trimmedName = uploaderName.trim();
		if (info.uploader_name === 'required' && !trimmedName) {
			toasts.show('Enter your name before uploading', 'error');
			uploadDetails?.focusName();
			return;
		}
		const maxFileBytes = info.max_file_bytes;
		const allowedFiles = maxFileBytes === null ? files : files.filter((file) => file.size <= maxFileBytes);
		const skippedCount = files.length - allowedFiles.length;
		if (skippedCount > 0 && maxFileBytes !== null) {
			toasts.show(
				`${skippedCount} ${skippedCount === 1 ? 'file is' : 'files are'} over the ${formatBytes(maxFileBytes)} limit and ${skippedCount === 1 ? 'was' : 'were'} skipped`,
				'error'
			);
		}
		if (allowedFiles.length > 0) {
			uploads.addToShare(allowedFiles, token, targetFolderId, trimmedName || undefined);
		}
	}

	function handleInputFiles(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		uploadFiles([...(input.files ?? [])]);
		input.value = '';
	}

	function handleDragOver(event: DragEvent) {
		if (permissions?.can_upload && isFileDrag(event)) {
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
		if (!permissions?.can_upload || !isFileDrag(event)) {
			return;
		}
		event.preventDefault();
		uploadFiles([...(event.dataTransfer?.files ?? [])]);
	}

	function openPreview(file: NodeView, siblings: NodeView[]) {
		preview.open(file, siblings, sharedLinkSource(token, permissions?.can_download ?? false));
	}

	function rootFile(): NodeView | null {
		return root && root.kind === 'file' ? root : null;
	}
	import PageHead from '$lib/components/PageHead.svelte';
</script>

<PageHead
	title={pageState === 'password' ? 'Protected link' : (root?.name ?? 'Shared link')}
	description={info?.shared_by ? `Shared by ${info.shared_by}` : 'Files shared with you'}
/>

<svelte:head>
	<meta name="referrer" content="no-referrer" />
</svelte:head>

{#if opensInEditor && info}
	<SharedEditor {token} {info} />
{:else}
	<div class="flex min-h-dvh flex-col bg-sidebar">
		<header class="flex h-12 shrink-0 items-center gap-3 px-4">
			<Logo size="small" />
			<span class="hidden text-xs text-ink-faint sm:inline">
				{#if info?.shared_by}Shared by <span class="font-medium text-ink-muted">{info.shared_by}</span>{/if}
			</span>
			<div class="flex-1"></div>
			<ThemeToggle />
		</header>

		<main class="flex flex-1 flex-col px-2 pb-2 sm:px-3 sm:pb-3">
			{#if pageState === 'loading'}
				<div class="flex-1 rounded-md border border-line bg-canvas p-3">
					<ItemsSkeleton viewMode="list" />
				</div>
			{:else if pageState === 'password'}
				<div class="flex flex-1 items-center justify-center p-4">
					<PasswordGate {token} onunlocked={loadInfo} />
				</div>
			{:else if pageState === 'error'}
				<div class="flex-1 rounded-md border border-line bg-canvas">
					<EmptyState icon={IconLinkBreak} title="Link unavailable" description={pageError} />
				</div>
			{:else if info && root}
				<section
					class="relative flex flex-1 flex-col rounded-md border border-line bg-canvas"
					aria-label="Shared content"
					ondragover={handleDragOver}
					ondragleave={handleDragLeave}
					ondrop={handleDrop}
				>
					<div class="flex flex-wrap items-center gap-2 px-3 py-2 sm:px-4">
						<nav class="flex min-w-0 flex-1 items-center gap-0.5 font-mono text-[13px]" aria-label="Folder path">
							{#if isFolderShare && folder && currentFolderId !== 'root'}
								<button
									type="button"
									class="truncate rounded-sm px-1 py-0.5 text-ink-muted hover:bg-subtle hover:text-ink"
									onclick={() => openFolder('root')}
								>
									{root.name}
								</button>
								{#each folder.path.slice(1) as crumb (crumb.id)}
									<span class="text-ink-faint/70">/</span>
									<button
										type="button"
										class="hidden truncate rounded-sm px-1 py-0.5 text-ink-muted hover:bg-subtle hover:text-ink sm:block"
										onclick={() => openFolder(crumb.id)}
									>
										{crumb.name}
									</button>
								{/each}
								<span class="text-ink-faint/70">/</span>
								<h1 class="truncate px-1 font-sans text-[15px] font-semibold">{folder.folder.name}</h1>
							{:else}
								<FileIcon category={root.kind === 'folder' ? 'folder' : root.category} class="mr-1 size-5" />
								<h1 class="truncate font-sans text-[15px] font-semibold">{root.name}</h1>
							{/if}
						</nav>

						{#if canSearch}
							<label class="relative order-last w-full sm:order-none sm:w-56">
								<IconSearch class="pointer-events-none absolute top-1/2 left-2 size-3.5 -translate-y-1/2 text-ink-faint" />
								<input
									type="search"
									bind:value={searchText}
									placeholder="Search in this folder"
									aria-label="Search in this shared folder"
									class="h-7 w-full rounded-md border border-line bg-surface pr-2 pl-7 text-[13px] outline-none focus:border-accent"
								/>
							</label>
						{/if}
						<span class="rounded-sm bg-subtle px-1.5 py-0.5 font-mono text-[10px] text-ink-muted">
							{LINK_TYPE_LABELS[info.permissions.link_type]}
						</span>
						{#if permissions?.can_upload}
							<Button variant="primary" onclick={() => fileInput?.click()}>
								<IconUpload class="size-4" />
								Upload
							</Button>
						{/if}
						{#if isFolderShare && permissions?.can_download && folder}
							<a
								class="inline-flex h-7 items-center gap-1.5 rounded-md border border-line bg-surface px-2.5 text-[13px] font-medium hover:bg-subtle"
								href={sharedArchiveUrl(token, [folder.folder.id])}
								download
							>
								<IconDownload class="size-4" />
								<span class="hidden sm:inline">Download all</span>
							</a>
						{/if}
					</div>

					{#if permissions?.can_upload}
						<UploadDetailsBar
							bind:this={uploadDetails}
							bind:uploaderName
							nameMode={info.uploader_name}
							maxFileBytes={info.max_file_bytes}
						/>
					{/if}

					<div class="min-h-0 flex-1 overflow-y-auto px-2 pb-24 sm:px-3">
						{#if rootFile()}
							{@const file = rootFile()}
							{#if file}
								<div class="flex h-full flex-col items-center justify-center gap-3 py-12 text-center">
									<FileIcon category={file.category} class="size-16" />
									<div>
										<p class="font-semibold">{file.name}</p>
										<p class="font-mono text-[11px] text-ink-faint">
											{formatBytes(file.size_bytes)}, {formatDateTime(file.updated_at)}
										</p>
									</div>
									<div class="flex gap-2">
										<button
											type="button"
											class="inline-flex h-7 items-center gap-1.5 rounded-md border border-line bg-surface px-2.5 text-[13px] font-medium hover:bg-subtle"
											onclick={() => openPreview(file, [file])}
										>
											Preview
										</button>
										{#if permissions?.can_download}
											<a
												class="inline-flex h-7 items-center gap-1.5 rounded-md bg-accent px-2.5 text-[13px] font-medium text-accent-foreground hover:bg-accent-hover"
												href={sharedFileUrl(token, file.id)}
												download={file.name}
											>
												<IconDownload class="size-4" />
												Download
											</a>
										{/if}
									</div>
								</div>
							{/if}
						{:else if isSearching}
							<SharedSearch
								{token}
								bind:text={searchText}
								onopenfolder={openFolder}
								onopenfile={(file, siblings) => openPreview(file, siblings)}
							/>
						{:else if !permissions?.can_browse}
							<EmptyState
								icon={IconUploadCloud}
								title="Send files to {root.name}"
								description="Drop files here or use the Upload button. You will not see other files in this folder."
							/>
						{:else if isFolderLoading && !folder}
							<ItemsSkeleton viewMode="list" />
						{:else if folder && folder.items.length === 0}
							<EmptyState icon={IconEmpty} title="This folder is empty" />
						{:else if folder}
							<SharedItemList
								{token}
								items={folder.items}
								canDownload={permissions?.can_download ?? false}
								onopenfolder={openFolder}
								onopenfile={(file) => openPreview(file, folder?.items ?? [file])}
							/>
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
				</section>
				{#if info.expires_at}
					<p class="mt-2 text-center font-mono text-[10px] text-ink-faint">
						Link expires {formatDateTime(info.expires_at)}
					</p>
				{/if}
			{/if}
		</main>
	</div>
{/if}

<UploadPanel />
<Toaster />

<PreviewViewer />
