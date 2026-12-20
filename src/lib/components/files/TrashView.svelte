<script lang="ts">
	import { onMount } from 'svelte';
	import IconRotateCcw from '~icons/ph/arrow-counter-clockwise';
	import IconTrash from '~icons/ph/trash';
	import IconTrashEmpty from '~icons/ph/trash-duotone';
	import { errorMessage } from '$lib/api/client';
	import { emptyTrash as emptyPersonalTrash } from '$lib/api/me';
	import {
		deleteNodePermanently,
		fetchGroupTrash,
		fetchTrash,
		groupFilesHref,
		restoreNode,
		type NodeView
	} from '$lib/api/nodes';
	import { emptyGroupTrash, type Group } from '$lib/api/people';
	import { formatBytes, formatTimestamp, pluralizeItems } from '$lib/format';
	import { storage } from '$lib/stores/storage.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import GroupBadge from '$lib/components/groups/GroupBadge.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import ConfirmDialog from '$lib/components/ui/ConfirmDialog.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FileIcon from './FileIcon.svelte';
	import ItemsSkeleton from './ItemsSkeleton.svelte';

	type ConfirmState = { mode: 'delete'; node: NodeView } | { mode: 'empty' };

	let { group = null }: { group?: Group | null } = $props();

	const canErase = $derived(group === null || group.role === 'manager');
	const emptyMessage = $derived(
		group
			? `Everything in the trash of ${group.name} will be deleted forever, for every member. This cannot be undone.`
			: 'Everything in your trash will be deleted forever. This cannot be undone. Group files are not affected.'
	);

	let items = $state<NodeView[]>([]);
	let isLoading = $state(true);
	let loadError = $state('');
	let confirmation = $state<ConfirmState | null>(null);

	async function load() {
		isLoading = true;
		loadError = '';
		try {
			items = group ? await fetchGroupTrash(group.id) : await fetchTrash();
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	function refresh() {
		load();
		storage.refresh();
	}

	onMount(load);

	async function restore(item: NodeView) {
		try {
			const restored = await restoreNode(item.id);
			toasts.show(`Restored ${restored.name}`);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
		refresh();
	}

	async function deleteForever(item: NodeView) {
		try {
			await deleteNodePermanently(item.id);
			toasts.show(`Deleted ${item.name} forever`);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
		refresh();
	}

	async function emptyTrash() {
		try {
			const result = group ? await emptyGroupTrash(group.id) : await emptyPersonalTrash();
			toasts.show(`Deleted ${pluralizeItems(result.deleted)} forever`);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
		refresh();
	}

	async function confirmAction() {
		if (!confirmation) {
			return;
		}
		if (confirmation.mode === 'delete') {
			await deleteForever(confirmation.node);
		} else {
			await emptyTrash();
		}
	}
</script>

<section class="flex h-full flex-col" aria-label="Trash">
	<div class="mb-1 flex shrink-0 items-center gap-2 bg-canvas px-3 py-2 sm:px-4">
		<div class="flex min-w-0 flex-1 items-center gap-1.5">
			<a href="/" class="shrink-0 rounded-sm px-1 py-0.5 font-mono text-[13px] font-semibold tracking-tighter text-ink-muted hover:bg-subtle hover:text-ink">
				Z:<span class="text-accent">//</span>
			</a>
			{#if group}
				<a href={groupFilesHref(group.id)} class="flex min-w-0 items-center gap-1.5 hover:underline">
					<span class="[&>span]:size-5 [&>span]:rounded-sm"><GroupBadge icon={group.icon} color={group.color} /></span>
					<span class="truncate text-[13px] text-ink-muted" translate="no">{group.name}</span>
				</a>
				<span class="text-ink-faint/70" aria-hidden="true">/</span>
			{/if}
			<IconTrashEmpty class="size-4 shrink-0 text-accent" />
			<h1 class="truncate text-[15px] font-semibold tracking-tight">Trash</h1>
			<span class="hidden truncate text-xs text-ink-faint lg:inline">
				{canErase ? 'Items stay here until you restore or delete them' : 'You can restore items. Only managers can delete them forever'}
			</span>
		</div>
		{#if canErase}
			<Button onclick={() => (confirmation = { mode: 'empty' })} disabled={items.length === 0}>
				<IconTrash class="size-4" />
				<span class="hidden sm:inline">Empty trash</span>
			</Button>
		{/if}
	</div>

	<div class="min-h-0 flex-1 overflow-y-auto px-2 pb-24 sm:px-3">
		{#if loadError}
			<FormError message={loadError} />
		{:else if isLoading && items.length === 0}
			<div class="-mx-3 h-full sm:-mx-6">
				<ItemsSkeleton viewMode="list" />
			</div>
		{:else if items.length === 0}
			<EmptyState icon={IconTrashEmpty} title="Trash is empty" description="Deleted items show up here" />
		{:else}
			<div
				class="grid grid-cols-[minmax(0,1fr)_auto] sticky top-0 z-10 gap-3 bg-canvas py-1.5 pr-2 pl-2 text-[11px] font-medium text-ink-faint sm:grid-cols-[minmax(0,1fr)_8rem_5rem_12rem]"
			>
				<span>Name</span>
				<span class="hidden sm:block">Deleted</span>
				<span class="hidden text-right sm:block">Size</span>
				<span></span>
			</div>
			<ul class="pt-1">
				{#each items as item (item.id)}
					<li
						class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-3 rounded-sm py-1 pr-1 pl-2 hover:bg-subtle sm:grid-cols-[minmax(0,1fr)_8rem_5rem_12rem]"
					>
						<span class="flex min-w-0 items-center gap-3 sm:gap-2">
							<FileIcon
								category={item.kind === 'folder' ? 'folder' : item.category}
								class="size-5 sm:size-4"
							/>
							<span class="flex min-w-0 flex-col">
								<span class="truncate">{item.name}</span>
								<span class="truncate text-xs text-ink-faint sm:hidden">
									{item.trashed_at ? `Deleted ${formatTimestamp(item.trashed_at)}` : ''}
								</span>
							</span>
						</span>
						<span class="hidden font-mono text-[11px] text-ink-faint sm:block">
							{item.trashed_at ? formatTimestamp(item.trashed_at) : ''}
						</span>
						<span class="hidden text-right font-mono text-[11px] text-ink-faint tabular-nums sm:block">
							{item.kind === 'folder' ? '-' : formatBytes(item.size_bytes)}
						</span>
						<span class="flex justify-end gap-1">
							<Button
								variant="ghost"
								onclick={() => restore(item)}
								aria-label="Restore {item.name}"
								title="Restore"
							>
								<IconRotateCcw class="size-4" />
								<span class="hidden sm:inline">Restore</span>
							</Button>
							{#if canErase}
								<Button
									variant="ghost"
									class="hover:bg-danger-soft hover:text-danger"
									onclick={() => (confirmation = { mode: 'delete', node: item })}
									aria-label="Delete {item.name} forever"
									title="Delete forever"
								>
									<IconTrash class="size-4" />
									<span class="hidden sm:inline">Delete</span>
								</Button>
							{/if}
						</span>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
</section>

<ConfirmDialog
	open={confirmation !== null}
	title={confirmation?.mode === 'empty' ? 'Empty trash' : 'Delete forever'}
	message={confirmation?.mode === 'delete'
		? `"${confirmation.node.name}" will be deleted forever. This cannot be undone.`
		: emptyMessage}
	confirmLabel="Delete forever"
	danger
	onconfirm={confirmAction}
	onclose={() => (confirmation = null)}
/>
