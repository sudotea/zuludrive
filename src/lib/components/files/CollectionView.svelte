<script lang="ts">
	import { onMount, untrack, type Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { preview } from '$lib/stores/preview.svelte';
	import { errorMessage } from '$lib/api/client';
	import type { NodeView } from '$lib/api/nodes';
	import {
		downloadItems,
		openItem,
		showItemLocation,
		toggleStars,
		trashItems,
		uploadNewVersion
	} from '$lib/files/item-actions';
	import { ItemInteractions } from '$lib/files/item-interactions';
	import { handleItemKeydown } from '$lib/files/item-keyboard';
	import { buildItemMenu } from '$lib/files/item-menu';
	import type { IconComponent, MenuEntry } from '$lib/files/menu';
	import { Selection } from '$lib/files/selection.svelte';
	import { onFolderChanged } from '$lib/stores/file-events';
	import ContextMenu from '$lib/components/ui/ContextMenu.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import ItemDialogs, { type NameDialogState, type PickerState } from './ItemDialogs.svelte';
	import ItemsSkeleton from './ItemsSkeleton.svelte';
	import ItemsView from './ItemsView.svelte';
	import SelectionBar from './SelectionBar.svelte';
	import ViewToggle from './ViewToggle.svelte';

	type Props = {
		title: string;
		description?: string;
		emptyIcon: IconComponent;
		emptyTitle: string;
		emptyDescription?: string;
		canEdit: boolean;
		load: () => Promise<NodeView[]>;
		snippets?: Record<string, string>;
		headerControls?: Snippet;
		subheader?: Snippet;
	};

	let {
		title,
		description,
		emptyIcon,
		emptyTitle,
		emptyDescription,
		canEdit,
		load,
		snippets,
		headerControls,
		subheader
	}: Props = $props();

	const HeaderIcon = $derived(emptyIcon);

	let items = $state<NodeView[]>([]);
	let isLoading = $state(true);
	let loadError = $state('');
	let contextMenu = $state<{ x: number; y: number; entries: MenuEntry[] } | null>(null);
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

	const selection = new Selection();
	const selectedItems = $derived(items.filter((item) => selection.has(item.id)));

	const interactions = new ItemInteractions({
		getItems: () => items,
		getCanEdit: () => false,
		selection,
		onopen: (item: NodeView) => openItem(item, items, previewActions),
		onitemmenu: openItemMenu
	});

	function foldersFirst(nodes: NodeView[]): NodeView[] {
		return [...nodes.filter((node) => node.kind === 'folder'), ...nodes.filter((node) => node.kind === 'file')];
	}

	async function refresh(loader: () => Promise<NodeView[]> = load) {
		isLoading = true;
		loadError = '';
		try {
			items = foldersFirst(await loader());
			selection.retain(items.map((item) => item.id));
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	$effect(() => {
		const currentLoader = load;
		untrack(() => refresh(currentLoader));
	});

	onMount(() => onFolderChanged(() => refresh()));

	function trashSelected() {
		const nodeIds = [...selection.ids];
		selection.clear();
		trashItems(nodeIds);
	}

	function openItemMenu(x: number, y: number, item: NodeView, index: number) {
		selection.ensureSelected(item.id, index);
		const entries = buildItemMenu(selectedItems, canEdit, {
			onopen: (item: NodeView) => openItem(item, items, previewActions),
			ondownload: () => downloadItems(selectedItems),
			onstar: () => toggleStars(selectedItems),
			onrename: (node) => (nameDialog = { mode: 'rename', node }),
			onmove: () => (picker = { mode: 'move', nodeIds: [...selection.ids] }),
			oncopy: () => (picker = { mode: 'copy', nodeIds: [...selection.ids] }),
			onshowlocation: showItemLocation,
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

	function handleKeydown(event: KeyboardEvent) {
		handleItemKeydown(event, {
			items,
			selection,
			canEdit,
			onopen: (item: NodeView) => openItem(item, items, previewActions),
			onrename: (node) => (nameDialog = { mode: 'rename', node }),
			ontrash: trashSelected
		});
	}
</script>

<section class="flex h-full flex-col" aria-label={title}>
	<div class="mb-1 flex shrink-0 items-center gap-2 bg-canvas px-3 py-2 sm:px-4">
		<div class="flex min-w-0 flex-1 items-center gap-1.5">
			<a href="/" class="shrink-0 rounded-sm px-1 py-0.5 font-mono text-[13px] font-semibold tracking-tighter text-ink-muted hover:bg-subtle hover:text-ink">
				Z:<span class="text-accent">//</span>
			</a>
			<HeaderIcon class="size-4 shrink-0 text-accent" />
			<h1 class="truncate text-[15px] font-semibold tracking-tight">{title}</h1>
			{#if description}
				<span class="hidden truncate text-xs text-ink-faint lg:inline">{description}</span>
			{/if}
		</div>
		{#if items.length > 0}
			<span class="hidden font-mono text-[11px] text-ink-faint tabular-nums sm:inline">
				{items.length} item{items.length === 1 ? '' : 's'}
			</span>
		{/if}
		{@render headerControls?.()}
		<ViewToggle />
	</div>

	{#if subheader}
		<div class="shrink-0 px-3 pb-2 sm:px-4">
			{@render subheader()}
		</div>
	{/if}

	{#if selection.size > 0}
		<SelectionBar
			count={selection.size}
			{canEdit}
			ondownload={() => downloadItems(selectedItems)}
			onmove={() => (picker = { mode: 'move', nodeIds: [...selection.ids] })}
			ontrash={trashSelected}
			onclear={() => selection.clear()}
		/>
	{/if}

	<div class="min-h-0 flex-1">
		{#if loadError}
			<div class="px-2 sm:px-3"><FormError message={loadError} /></div>
		{:else if isLoading && items.length === 0}
			<ItemsSkeleton />
		{:else if items.length === 0}
			<EmptyState icon={emptyIcon} title={emptyTitle} description={emptyDescription} />
		{:else}
			<ItemsView {items} {selection} {interactions} {snippets} onkeydown={handleKeydown} />
		{/if}
	</div>
</section>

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
