<script lang="ts">
	import IconCaretRight from '~icons/ph/caret-right';
	import IconHardDrive from '~icons/ph/hard-drive-fill';
	import type { FolderTree } from '$lib/files/folder-tree.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import FileIcon from './FileIcon.svelte';

	const INDENT_PX = 18;
	const BASE_PADDING_PX = 6;

	type Props = {
		tree: FolderTree;
		rootId: string;
		rootLabel: string;
		selectedId: string;
		onselect: (folderId: string) => void;
	};

	let { tree, rootId, rootLabel, selectedId, onselect }: Props = $props();

	function rowClass(folderId: string): string {
		const base = 'group flex h-8 w-full cursor-default items-center gap-1.5 rounded-sm pr-2 text-left select-none';
		return folderId === selectedId ? `${base} bg-accent-soft font-medium text-accent` : `${base} text-ink hover:bg-subtle`;
	}

	function indent(depth: number): string {
		return `padding-left: ${BASE_PADDING_PX + depth * INDENT_PX}px`;
	}
</script>

{#snippet caret(folderId: string, label: string)}
	{#if tree.hasNoSubfolders(folderId)}
		<span class="size-5 shrink-0"></span>
	{:else}
		<button
			type="button"
			tabindex="-1"
			class="flex size-5 shrink-0 items-center justify-center rounded-sm text-ink-faint hover:bg-line hover:text-ink"
			aria-label="{tree.isExpanded(folderId) ? 'Collapse' : 'Expand'} {label}"
			onclick={(event) => {
				event.stopPropagation();
				tree.toggle(folderId);
			}}
		>
			<IconCaretRight class="size-3.5 transition-transform {tree.isExpanded(folderId) ? 'rotate-90' : ''}" />
		</button>
	{/if}
{/snippet}

{#snippet branch(folderId: string, depth: number)}
	{@const branchState = tree.branch(folderId)}
	{#if branchState?.isLoading}
		<div class="flex h-8 items-center gap-2" style={indent(depth)} role="status" aria-label="Loading folders">
			<span class="size-5 shrink-0"></span>
			<Skeleton class="size-4 shrink-0" />
			<Skeleton class="h-3 w-32" />
		</div>
	{:else if branchState?.error}
		<p class="flex h-8 items-center text-xs text-danger" style={indent(depth + 1)}>{branchState.error}</p>
	{:else if branchState}
		<ul role="group">
			{#each branchState.folders as folder (folder.id)}
				{@const isExpanded = tree.isExpanded(folder.id)}
				<li role="treeitem" aria-expanded={isExpanded} aria-selected={folder.id === selectedId}>
					<div
						class={rowClass(folder.id)}
						style={indent(depth)}
						role="button"
						tabindex="0"
						onclick={() => onselect(folder.id)}
						ondblclick={() => tree.toggle(folder.id)}
						onkeydown={(event) => {
							if (event.key === 'Enter' || event.key === ' ') {
								event.preventDefault();
								onselect(folder.id);
							} else if (event.key === 'ArrowRight') {
								tree.expand(folder.id);
							} else if (event.key === 'ArrowLeft') {
								tree.collapse(folder.id);
							}
						}}
					>
						{@render caret(folder.id, folder.name)}
						<FileIcon category="folder" color={folder.color} class="size-4.5 shrink-0" />
						<span class="truncate">{folder.name}</span>
					</div>
					{#if isExpanded}
						{@render branch(folder.id, depth + 1)}
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
{/snippet}

<ul role="tree" aria-label="Folders" class="text-[13px]">
	<li role="treeitem" aria-expanded={tree.isExpanded(rootId)} aria-selected={rootId === selectedId}>
		<div
			class={rowClass(rootId)}
			style={indent(0)}
			role="button"
			tabindex="0"
			onclick={() => onselect(rootId)}
			ondblclick={() => tree.toggle(rootId)}
			onkeydown={(event) => {
				if (event.key === 'Enter' || event.key === ' ') {
					event.preventDefault();
					onselect(rootId);
				}
			}}
		>
			{@render caret(rootId, rootLabel)}
			<IconHardDrive class="size-4.5 shrink-0 text-ink-muted" />
			<span class="truncate">{rootLabel}</span>
		</div>
		{#if tree.isExpanded(rootId)}
			{@render branch(rootId, 1)}
		{/if}
	</li>
</ul>
