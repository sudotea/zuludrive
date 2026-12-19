<script lang="ts">
	import { untrack } from 'svelte';
	import { errorMessage } from '$lib/api/client';
	import { ROOT_ID, fetchNodeDetails } from '$lib/api/nodes';
	import { FolderTree as FolderTreeState } from '$lib/files/folder-tree.svelte';
	import { workspace } from '$lib/stores/workspace.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FolderTree from './FolderTree.svelte';

	const ROOT_LABEL = 'My Drive';

	type Props = {
		open: boolean;
		title: string;
		actionLabel: string;
		excludedIds: string[];
		onconfirm: (targetFolderId: string) => Promise<void>;
		onclose: () => void;
	};

	let { open, title, actionLabel, excludedIds, onconfirm, onclose }: Props = $props();

	const tree = new FolderTreeState();

	let selectedId = $state(ROOT_ID);
	let selectedPath = $state('');
	let canEditTarget = $state(false);
	let isCheckingTarget = $state(false);
	let isSubmitting = $state(false);
	let loadError = $state('');
	let selectionRequest = 0;

	async function selectFolder(folderId: string) {
		const requestNumber = ++selectionRequest;
		selectedId = folderId;
		isCheckingTarget = true;
		loadError = '';
		try {
			const details = await fetchNodeDetails(folderId);
			if (requestNumber !== selectionRequest) {
				return;
			}
			const names = [...details.path.map((crumb) => crumb.name), ...(details.node ? [details.node.name] : [])];
			selectedPath = names.join('/');
			canEditTarget = details.can_edit;
		} catch (error) {
			if (requestNumber === selectionRequest) {
				loadError = errorMessage(error);
				canEditTarget = false;
			}
		} finally {
			if (requestNumber === selectionRequest) {
				isCheckingTarget = false;
			}
		}
	}

	async function start() {
		tree.reset(excludedIds);
		selectedPath = '';
		await tree.expand(ROOT_ID);
		const startId = workspace.currentFolderId;
		if (startId === ROOT_ID || excludedIds.includes(startId)) {
			await selectFolder(ROOT_ID);
			return;
		}
		try {
			const details = await fetchNodeDetails(startId);
			if (details.group) {
				await selectFolder(ROOT_ID);
				return;
			}
			await tree.expandPath(details.path.map((crumb) => crumb.id));
			await selectFolder(startId);
		} catch {
			await selectFolder(ROOT_ID);
		}
	}

	$effect(() => {
		if (open) {
			untrack(start);
		}
	});

	async function handleConfirm() {
		isSubmitting = true;
		try {
			await onconfirm(selectedId);
			onclose();
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isSubmitting = false;
		}
	}
</script>

<Dialog {open} {title} {onclose} size="lg">
	<p class="mb-2 text-[13px] text-ink-muted">Choose a folder. Double-click or use the arrow to open one.</p>

	<div class="h-[min(24rem,50vh)] overflow-y-auto rounded-md border border-line bg-canvas p-1.5">
		<FolderTree {tree} rootId={ROOT_ID} rootLabel={ROOT_LABEL} {selectedId} onselect={selectFolder} />
	</div>

	{#if loadError}
		<div class="mt-3"><FormError message={loadError} /></div>
	{/if}

	{#snippet footer()}
		<p class="mr-auto min-w-0 truncate self-center font-mono text-[12px] text-ink-muted" title="Z://{selectedPath}">
			Z:<span class="text-accent">//</span>{selectedPath}
		</p>
		<Button onclick={onclose} disabled={isSubmitting}>Cancel</Button>
		<Button variant="primary" onclick={handleConfirm} disabled={isSubmitting || isCheckingTarget || !canEditTarget}>
			{actionLabel}
		</Button>
	{/snippet}
</Dialog>
