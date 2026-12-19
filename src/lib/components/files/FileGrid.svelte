<script lang="ts">
	import IconEllipsis from '~icons/ph/dots-three-vertical-bold';
	import IconStarFill from '~icons/ph/star-fill';
	import IconLockFill from '~icons/ph/lock-simple-fill';
	import IconComments from '~icons/ph/chat-circle-text';
	import type { NodeView } from '$lib/api/nodes';
	import { formatBytes, formatTimestamp } from '$lib/format';
	import type { ItemInteractions } from '$lib/files/item-interactions';
	import type { Selection } from '$lib/files/selection.svelte';
	import type { ScrollViewport } from '$lib/files/scroll-viewport.svelte';
	import type { Box } from '$lib/files/virtual-list';
	import SelectBox from '$lib/components/ui/SelectBox.svelte';
	import FileIcon from './FileIcon.svelte';
	import TagChips from './TagChips.svelte';
	import Thumbnail from './Thumbnail.svelte';
	import VirtualItems from './VirtualItems.svelte';

	type Props = {
		items: NodeView[];
		selection: Selection;
		interactions: ItemInteractions;
		viewport: ScrollViewport;
	};

	let { items, selection, interactions, viewport }: Props = $props();

	let folderCards: ReturnType<typeof VirtualItems> | undefined = $state();
	let fileCards: ReturnType<typeof VirtualItems> | undefined = $state();

	const folders = $derived(items.filter((item) => item.kind === 'folder'));
	const files = $derived(items.filter((item) => item.kind === 'file'));

	const showCheckboxes = $derived(selection.size > 0 || interactions.isTouchDevice);

	function cardState(item: NodeView): string {
		if (interactions.dropTarget.isActive(item.id)) {
			return 'border-accent bg-accent-soft outline-2 -outline-offset-2 outline-accent';
		}
		return selection.has(item.id)
			? 'border-accent/50 bg-accent-soft'
			: 'border-line bg-surface hover:border-line-strong hover:bg-subtle';
	}

	export function idsInBox(box: Box): string[] {
		return [...(folderCards?.idsInBox(box) ?? []), ...(fileCards?.idsInBox(box) ?? [])];
	}

	export function scrollToIndex(index: number) {
		if (index < folders.length) {
			folderCards?.scrollToIndex(index);
		} else {
			fileCards?.scrollToIndex(index - folders.length);
		}
	}
</script>

{#snippet menuButton(item: NodeView, index: number)}
	<button
		type="button"
		class="shrink-0 rounded-sm p-0.5 text-ink-faint hover:bg-canvas hover:text-ink sm:opacity-0 sm:group-hover:opacity-100 sm:focus:opacity-100"
		aria-label="Actions for {item.name}"
		onclick={(event) => interactions.menuButton(event, item, index)}
	>
		<IconEllipsis class="size-4" />
	</button>
{/snippet}

{#snippet starBadge(item: NodeView)}
	{#if item.comment_count > 0}
		<span class="flex shrink-0 items-center gap-0.5 font-mono text-[10px] text-ink-faint" title="{item.comment_count} open comment threads">
			<IconComments class="size-3.5" />{item.comment_count}
		</span>
	{/if}
	{#if item.is_locked}
		<IconLockFill class="size-3.5 shrink-0 text-ink-muted" aria-label="Password protected" />
	{/if}
	{#if item.is_starred}
		<IconStarFill class="size-3.5 shrink-0 text-amber-400" />
	{/if}
{/snippet}

{#if folders.length > 0}
	<h2 class="mt-2 mb-1.5 px-0.5 text-[11px] font-medium text-ink-faint">Folders</h2>
	<VirtualItems
		bind:this={folderCards}
		items={folders}
		{viewport}
		class="mb-3 grid grid-cols-1 gap-2 min-[420px]:grid-cols-2 sm:grid-cols-[repeat(auto-fill,minmax(15rem,1fr))]"
	>
		{#snippet row(folder: NodeView, index: number)}
			<div
				role="option"
				aria-selected={selection.has(folder.id)}
				tabindex="-1"
				data-node-id={folder.id}
				draggable={interactions.isDraggable}
				class="group flex h-9 cursor-default items-center gap-2 rounded-md border pr-1 pl-2.5 select-none {cardState(
					folder
				)}"
				onclick={(event) => interactions.click(event, folder, index)}
				onkeydown={(event) => interactions.keydown(event, folder, index)}
				oncontextmenu={(event) => interactions.contextMenu(event, folder, index)}
				ondragstart={(event) => interactions.dragStart(event, folder, index)}
				ondragend={interactions.dragEnd}
				ondragover={(event) => interactions.dragOver(event, folder)}
				ondragleave={(event) => interactions.dragLeave(event, folder)}
				ondrop={(event) => interactions.drop(event, folder)}
			>
				<SelectBox
					checked={selection.has(folder.id)}
					label="Select {folder.name}"
					visible={showCheckboxes}
					onchange={() => interactions.toggle(folder, index)}
				/>
				<FileIcon category="folder" color={folder.color} class="size-4" />
				<span class="min-w-0 flex-1 truncate font-medium" translate="no">{folder.name}</span>
				<TagChips tags={folder.tags} limit={1} />
				{@render starBadge(folder)}
				{@render menuButton(folder, index)}
			</div>
		{/snippet}
	</VirtualItems>
{/if}

{#if files.length > 0}
	<h2 class="mt-2 mb-1.5 px-0.5 text-[11px] font-medium text-ink-faint">Files</h2>
	<VirtualItems
		bind:this={fileCards}
		items={files}
		{viewport}
		class="grid grid-cols-2 gap-3 sm:grid-cols-[repeat(auto-fill,minmax(14rem,1fr))]"
	>
		{#snippet row(file: NodeView, fileIndex: number)}
			{@const index = folders.length + fileIndex}
			<div
				role="option"
				aria-selected={selection.has(file.id)}
				tabindex="-1"
				data-node-id={file.id}
				draggable={interactions.isDraggable}
				class="group flex cursor-default flex-col overflow-hidden rounded-md border select-none {cardState(
					file
				)}"
				onclick={(event) => interactions.click(event, file, index)}
				onkeydown={(event) => interactions.keydown(event, file, index)}
				oncontextmenu={(event) => interactions.contextMenu(event, file, index)}
				ondragstart={(event) => interactions.dragStart(event, file, index)}
				ondragend={interactions.dragEnd}
			>
				<div class="relative flex aspect-[16/10] items-center justify-center overflow-hidden bg-subtle/70">
					<span class="absolute top-1.5 left-1.5 z-10">
						<SelectBox
							checked={selection.has(file.id)}
							label="Select {file.name}"
							visible={showCheckboxes}
							onchange={() => interactions.toggle(file, index)}
						/>
					</span>
					<Thumbnail {file} />
				</div>
				<div class="flex items-center gap-1.5 py-1.5 pr-1 pl-2">
					<FileIcon category={file.category} class="size-4" />
					<div class="min-w-0 flex-1">
						<p class="flex min-w-0 items-center gap-1.5">
							<span class="truncate font-medium" translate="no">{file.name}</span>
							<TagChips tags={file.tags} limit={1} />
						</p>
						<p class="truncate font-mono text-[10px] text-ink-faint">
							{formatBytes(file.size_bytes)}, {formatTimestamp(file.updated_at)}
						</p>
					</div>
					{@render starBadge(file)}
					{@render menuButton(file, index)}
				</div>
			</div>
		{/snippet}
	</VirtualItems>
{/if}
