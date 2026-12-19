<script lang="ts">
	import { untrack } from 'svelte';
	import IconDownload from '~icons/ph/download-simple';
	import IconRestore from '~icons/ph/arrow-counter-clockwise';
	import IconKeep from '~icons/ph/shield-check';
	import IconKeepFill from '~icons/ph/shield-check-fill';
	import IconTrash from '~icons/ph/trash';
	import IconUpload from '~icons/ph/upload-simple';
	import { errorMessage } from '$lib/api/client';
	import type { NodeView } from '$lib/api/nodes';
	import {
		deleteVersion,
		fetchVersions,
		restoreVersion,
		setKeepForever,
		versionDownloadUrl,
		type FileVersion
	} from '$lib/api/versions';
	import { formatBytes, formatDateTime } from '$lib/format';
	import { uploadNewVersion } from '$lib/files/item-actions';
	import { notifyFolderChanged, onFolderChanged } from '$lib/stores/file-events';
	import { storage } from '$lib/stores/storage.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	type Props = {
		file: NodeView | null;
		canEdit: boolean;
		onclose: () => void;
	};

	let { file, canEdit, onclose }: Props = $props();

	let versions = $state<FileVersion[]>([]);
	let isLoading = $state(false);
	let loadError = $state('');
	let busyVersionId = $state<string | null>(null);

	const skeletonRows = [0, 1, 2];
	const actionClass =
		'rounded-sm p-1 text-ink-faint hover:bg-subtle hover:text-ink disabled:cursor-not-allowed disabled:opacity-40';

	async function load(fileId: string) {
		isLoading = true;
		loadError = '';
		try {
			versions = await fetchVersions(fileId);
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	$effect(() => {
		const currentFile = file;
		if (!currentFile) {
			return;
		}
		untrack(() => {
			versions = [];
			load(currentFile.id);
		});
		return onFolderChanged(() => load(currentFile.id));
	});

	async function runVersionAction(versionId: string, action: () => Promise<unknown>, successMessage: string) {
		if (!file) {
			return;
		}
		busyVersionId = versionId;
		try {
			await action();
			toasts.show(successMessage);
			notifyFolderChanged();
			storage.refresh();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			busyVersionId = null;
		}
	}

	function restore(version: FileVersion) {
		if (file) {
			const fileId = file.id;
			runVersionAction(version.id, () => restoreVersion(fileId, version.id), 'Version restored');
		}
	}

	function toggleKeep(version: FileVersion) {
		if (file) {
			const fileId = file.id;
			const keep = !version.keep_forever;
			runVersionAction(
				version.id,
				() => setKeepForever(fileId, version.id, keep),
				keep ? 'Version will be kept forever' : 'Version can be cleaned up automatically'
			);
		}
	}

	function remove(version: FileVersion) {
		if (file) {
			const fileId = file.id;
			runVersionAction(version.id, () => deleteVersion(fileId, version.id), 'Version deleted');
		}
	}
</script>

<Dialog open={file !== null} title="Version history" {onclose} size="lg">
	{#if file}
		<p class="mb-2 truncate font-mono text-[11px] text-ink-faint">{file.name}</p>
	{/if}

	{#if loadError}
		<FormError message={loadError} />
	{:else if isLoading && versions.length === 0}
		<div role="status" aria-label="Loading versions" class="space-y-1">
			{#each skeletonRows as row (row)}
				<div class="flex items-center gap-3 rounded-md px-2 py-2">
					<div class="flex-1 space-y-1.5">
						<Skeleton class="h-3 w-40" />
						<Skeleton class="h-2.5 w-24" />
					</div>
					<Skeleton class="h-5 w-20" />
				</div>
			{/each}
		</div>
	{:else}
		<ol class="-mx-1 max-h-80 space-y-0.5 overflow-y-auto">
			{#each versions as version, index (version.id)}
				{@const isBusy = busyVersionId === version.id}
				<li
					class="flex items-center gap-2 rounded-md px-2 py-1.5 {version.is_current
						? 'bg-accent-soft'
						: 'hover:bg-subtle'}"
				>
					<span
						class="flex size-6 shrink-0 items-center justify-center rounded-sm font-mono text-[10px] font-semibold {version.is_current
							? 'bg-accent text-accent-foreground'
							: 'bg-subtle text-ink-muted'}"
					>
						v{versions.length - index}
					</span>
					<div class="min-w-0 flex-1">
						<p class="flex items-center gap-1.5 truncate">
							<span class="font-medium">{formatDateTime(version.created_at)}</span>
							{#if version.is_current}
								<span class="font-mono text-[10px] font-semibold text-accent uppercase">Current</span>
							{/if}
						</p>
						<p class="truncate font-mono text-[10px] text-ink-faint">
							{formatBytes(version.size_bytes)}{version.created_by_name ? `, ${version.created_by_name}` : ''}
						</p>
					</div>

					<div class="flex shrink-0 items-center gap-0.5">
						<a
							class={actionClass}
							href={file ? versionDownloadUrl(file.id, version.id) : undefined}
							download={file?.name}
							aria-label="Download this version"
							title="Download"
						>
							<IconDownload class="size-4" />
						</a>
						{#if canEdit}
							<button
								type="button"
								class="{actionClass} {version.keep_forever ? 'text-accent' : ''}"
								aria-label={version.keep_forever ? 'Stop keeping forever' : 'Keep forever'}
								title={version.keep_forever ? 'Kept forever' : 'Keep forever'}
								aria-pressed={version.keep_forever}
								disabled={isBusy || version.is_current}
								onclick={() => toggleKeep(version)}
							>
								{#if version.keep_forever}
									<IconKeepFill class="size-4" />
								{:else}
									<IconKeep class="size-4" />
								{/if}
							</button>
							<button
								type="button"
								class={actionClass}
								aria-label="Restore this version"
								title="Restore"
								disabled={isBusy || version.is_current}
								onclick={() => restore(version)}
							>
								<IconRestore class="size-4" />
							</button>
							<button
								type="button"
								class="{actionClass} hover:bg-danger-soft hover:text-danger"
								aria-label="Delete this version"
								title="Delete"
								disabled={isBusy || version.is_current}
								onclick={() => remove(version)}
							>
								<IconTrash class="size-4" />
							</button>
						{/if}
					</div>
				</li>
			{/each}
		</ol>
		<p class="mt-2 text-xs text-ink-faint">
			Old versions are removed after 30 days or once there are 100 newer ones, unless kept forever.
		</p>
	{/if}

	{#snippet footer()}
		{#if canEdit && file}
			{@const currentFile = file}
			<Button onclick={() => uploadNewVersion(currentFile)}>
				<IconUpload class="size-4" />
				Upload new version
			</Button>
		{/if}
		<Button variant="primary" onclick={onclose}>Done</Button>
	{/snippet}
</Dialog>
