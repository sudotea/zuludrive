<script lang="ts">
	import IconEllipsis from '~icons/ph/dots-three-vertical-bold';
	import IconStarFill from '~icons/ph/star-fill';
	import IconLockFill from '~icons/ph/lock-simple-fill';
	import { session } from '$lib/stores/session.svelte';
	import UserAvatar from '$lib/components/UserAvatar.svelte';
	import IconComments from '~icons/ph/chat-circle-text';
	import type { NodeView } from '$lib/api/nodes';
	import { formatBytes, formatTimestamp } from '$lib/format';
	import type { ItemInteractions } from '$lib/files/item-interactions';
	import type { Selection } from '$lib/files/selection.svelte';
	import type { ScrollViewport } from '$lib/files/scroll-viewport.svelte';
	import type { Box } from '$lib/files/virtual-list';
	import SelectBox from '$lib/components/ui/SelectBox.svelte';
	import FileIcon from './FileIcon.svelte';
	import SearchSnippet from './SearchSnippet.svelte';
	import TagChips from './TagChips.svelte';
	import VirtualItems from './VirtualItems.svelte';

	const HEADER_HEIGHT_PX = 28;
	const GRID_COLUMNS =
		'grid-cols-[minmax(0,1fr)_2rem] sm:grid-cols-[minmax(0,1fr)_5.5rem_2rem] md:grid-cols-[minmax(0,1fr)_10rem_5.5rem_2rem] lg:grid-cols-[minmax(0,1fr)_10rem_10rem_5.5rem_2rem]';

	type Props = {
		items: NodeView[];
		selection: Selection;
		interactions: ItemInteractions;
		viewport: ScrollViewport;
		snippets?: Record<string, string>;
	};

	let { items, selection, interactions, viewport, snippets }: Props = $props();

	let rows: ReturnType<typeof VirtualItems> | undefined = $state();

	const selectedCount = $derived(items.filter((item) => selection.has(item.id)).length);
	const allSelected = $derived(items.length > 0 && selectedCount === items.length);
	const showCheckboxes = $derived(selection.size > 0 || interactions.isTouchDevice);

	function toggleAll() {
		if (allSelected) {
			selection.clear();
		} else {
			selection.selectAll(items.map((item) => item.id));
		}
	}

	function ownerLabel(item: NodeView): string {
		if (item.owner_user_id && item.owner_user_id === session.user?.id) return 'me';
		return item.owner_name ?? 'Unknown';
	}

	function modifierLabel(item: NodeView): string {
		return item.modified_by_name === session.user?.display_name ? 'me' : (item.modified_by_name ?? '');
	}

	function sizeLabel(item: NodeView): string {
		return item.kind === 'folder' ? '-' : formatBytes(item.size_bytes);
	}

	export function idsInBox(box: Box): string[] {
		return rows?.idsInBox(box) ?? [];
	}

	export function scrollToIndex(index: number) {
		rows?.scrollToIndex(index);
	}
</script>

<div
	class="grid {GRID_COLUMNS} sticky top-0 z-10 h-7 items-center gap-4 rounded-md bg-subtle pr-1 pl-2 text-[11px] font-medium tracking-wide text-ink-faint uppercase"
>
	<span class="group flex items-center gap-2">
		<SelectBox
			checked={allSelected}
			indeterminate={selectedCount > 0 && !allSelected}
			label={allSelected ? 'Clear selection' : 'Select all'}
			visible={showCheckboxes}
			onchange={toggleAll}
		/>
		Name
	</span>
	<span class="hidden lg:block">Owner</span>
	<span class="hidden md:block">Last modified</span>
	<span class="hidden text-right sm:block">Size</span>
	<span></span>
</div>

<div class="pt-0.5">
	<VirtualItems bind:this={rows} {items} {viewport} topInset={HEADER_HEIGHT_PX}>
		{#snippet row(item: NodeView, index: number)}
			{@const isSelected = selection.has(item.id)}
			<div
				role="option"
				aria-selected={isSelected}
				tabindex="-1"
				data-node-id={item.id}
				draggable={interactions.isDraggable}
				class="group grid {GRID_COLUMNS} min-h-10 scroll-mt-8 cursor-default items-center gap-4 rounded-md py-1.5 pr-1 pl-2 select-none {isSelected
					? 'bg-accent-soft'
					: 'hover:bg-subtle'} {interactions.dropTarget.isActive(item.id)
					? 'bg-accent-soft outline-2 -outline-offset-2 outline-accent'
					: ''}"
				onclick={(event) => interactions.click(event, item, index)}
				onkeydown={(event) => interactions.keydown(event, item, index)}
				oncontextmenu={(event) => interactions.contextMenu(event, item, index)}
				ondragstart={(event) => interactions.dragStart(event, item, index)}
				ondragend={interactions.dragEnd}
				ondragover={(event) => interactions.dragOver(event, item)}
				ondragleave={(event) => interactions.dragLeave(event, item)}
				ondrop={(event) => interactions.drop(event, item)}
			>
				<span class="flex min-w-0 items-center gap-2">
					<SelectBox
						checked={isSelected}
						label="Select {item.name}"
						visible={showCheckboxes}
						onchange={() => interactions.toggle(item, index)}
					/>
					<FileIcon category={item.kind === 'folder' ? 'folder' : item.category} color={item.color} class="size-5" />
					<span class="flex min-w-0 flex-col">
						<span class="flex min-w-0 items-center gap-1.5">
							<span class="truncate {isSelected ? 'font-medium text-accent' : ''}" translate="no">{item.name}</span>
							{#if item.is_locked}
								<IconLockFill class="size-3.5 shrink-0 text-ink-muted" aria-label="Password protected" />
							{/if}
							{#if item.is_starred}
								<IconStarFill class="size-3.5 shrink-0 text-amber-400" />
							{/if}
							<TagChips tags={item.tags} />
							{#if item.comment_count > 0}
								<span class="flex shrink-0 items-center gap-0.5 font-mono text-[10px] text-ink-faint" title="{item.comment_count} open comment threads">
									<IconComments class="size-3.5" />{item.comment_count}
								</span>
							{/if}
						</span>
						{#if snippets}
							<SearchSnippet snippet={snippets[item.id] ?? ''} class="h-4" />
						{/if}
						<span class="truncate text-xs text-ink-faint md:hidden" translate="no">
							{formatTimestamp(item.updated_at)}{item.kind === 'file' ? `, ${sizeLabel(item)}` : ''}
						</span>
					</span>
				</span>
				<span class="hidden min-w-0 items-center gap-2 lg:flex" translate="no">
					<UserAvatar name={item.owner_name ?? '?'} avatarUrl={item.owner_avatar_url ?? null} size="tiny" />
					<span class="truncate text-[12px] text-ink-muted">{ownerLabel(item)}</span>
				</span>
				<span class="hidden min-w-0 flex-col md:flex" translate="no">
					<span class="font-mono text-[11px] text-ink-muted">{formatTimestamp(item.updated_at)}</span>
					{#if item.modified_by_name}
						<span class="truncate text-[11px] text-ink-faint">by {modifierLabel(item)}</span>
					{/if}
				</span>
				<span class="hidden text-right font-mono text-[11px] text-ink-faint tabular-nums sm:block" translate="no">{sizeLabel(item)}</span>
				<button
					type="button"
					class="flex justify-center rounded-sm p-0.5 text-ink-faint hover:bg-surface hover:text-ink sm:opacity-0 sm:group-hover:opacity-100 sm:focus:opacity-100"
					aria-label="Actions for {item.name}"
					onclick={(event) => interactions.menuButton(event, item, index)}
				>
					<IconEllipsis class="size-4" />
				</button>
			</div>
		{/snippet}
	</VirtualItems>
</div>
