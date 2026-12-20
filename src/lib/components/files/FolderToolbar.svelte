<script lang="ts">
	import { folderHref, groupFilesHref, groupRootId, groupSettingsHref, groupTrashHref, ROOT_ID, type Breadcrumb, type GroupSpace, type NodeView } from '$lib/api/nodes';
	import IconGear from '~icons/ph/gear';
	import IconTrash from '~icons/ph/trash';
	import { formatBytes } from '$lib/format';
	import GroupBadge from '$lib/components/groups/GroupBadge.svelte';
	import { handleFolderDrop } from '$lib/files/drop-actions';
	import { DropTarget } from '$lib/files/drop-target.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import IconFunnel from '~icons/ph/funnel-simple';
	import SortMenu from './SortMenu.svelte';
	import ViewToggle from './ViewToggle.svelte';

	type Props = {
		path: Breadcrumb[];
		currentFolder: NodeView | null;
		canEdit: boolean;
		isLoading?: boolean;
		filterText?: string;
		group?: GroupSpace | null;
	};

	let { path, currentFolder, canEdit, isLoading = false, filterText = $bindable(''), group = null }: Props = $props();

	const rootId = $derived(group ? groupRootId(group.id) : ROOT_ID);
	const rootHref = $derived(group ? groupFilesHref(group.id) : folderHref(ROOT_ID));

	let filterInput: HTMLInputElement | undefined = $state();
	let lastFolderId = $state<string | null>(null);

	$effect(() => {
		const folderId = currentFolder?.id ?? null;
		if (folderId !== lastFolderId) {
			lastFolderId = folderId;
			filterText = '';
		}
	});

	const dropTarget = new DropTarget();

	const parentCrumb = $derived(path.length > 0 ? path[path.length - 1] : null);
	const hasHiddenAncestors = $derived(path.length > 1);

	function segmentClass(targetId: string): string {
		const base = 'truncate rounded-sm px-1 py-0.5 text-ink-muted hover:bg-subtle hover:text-ink';
		return dropTarget.isActive(targetId)
			? `${base} bg-accent-soft text-accent outline-2 -outline-offset-2 outline-accent`
			: base;
	}
</script>

{#snippet separator(extraClass: string = '')}
	<span class="shrink-0 text-ink-faint/70 {extraClass}" aria-hidden="true">/</span>
{/snippet}

<div class="mb-1 flex shrink-0 items-center gap-2 bg-canvas px-3 py-2 sm:px-4">
	<nav aria-label="Folder path" translate="no" class="flex min-w-0 flex-1 items-center gap-0.5 font-mono text-[13px]">
		<a
			href={rootHref}
			class="{segmentClass(rootId)} flex shrink-0 items-center gap-1.5 font-semibold tracking-tighter"
			title={group ? group.name : 'My Drive'}
			ondragover={(event) => dropTarget.over(event, rootId, canEdit)}
			ondragleave={(event) => dropTarget.leave(event, rootId)}
			ondrop={(event) => dropTarget.drop(event, rootId, canEdit, handleFolderDrop)}
		>
			{#if group}
				<span class="[&>span]:size-5 [&>span]:rounded-sm"><GroupBadge icon={group.icon} color={group.color} /></span>
				{#if currentFolder}
					<span class="font-sans tracking-tight">{group.name}</span>
				{/if}
			{:else}
				Z:<span class="text-accent">//</span>
			{/if}
		</a>
		{#if group && currentFolder}
			{@render separator()}
		{/if}

		{#if isLoading}
			<Skeleton class="ml-1 h-4 w-40" />
		{:else if !currentFolder}
			<h1 class="truncate py-0.5 pl-0.5 font-sans text-[15px] font-semibold tracking-tight">{group ? group.name : 'My Drive'}</h1>
		{:else}
			{#if hasHiddenAncestors}
				<span class="px-1 text-ink-faint sm:hidden" aria-hidden="true">..</span>
				{@render separator('sm:hidden')}
			{/if}
			{#each path as crumb, index (crumb.id)}
				{@const isParent = crumb.id === parentCrumb?.id}
				<span class="min-w-0 items-center gap-0.5 {isParent ? 'flex' : 'hidden sm:flex'}">
					{#if index > 0}
						{@render separator()}
					{/if}
					<a
						href={folderHref(crumb.id)}
						class={segmentClass(crumb.id)}
						ondragover={(event) => dropTarget.over(event, crumb.id, canEdit)}
						ondragleave={(event) => dropTarget.leave(event, crumb.id)}
						ondrop={(event) => dropTarget.drop(event, crumb.id, canEdit, handleFolderDrop)}
					>
						{crumb.name}
					</a>
				</span>
			{/each}
			{#if path.length > 0}
				{@render separator()}
			{/if}
			<h1 class="truncate px-1 py-0.5 font-sans text-[15px] font-semibold tracking-tight">
				{currentFolder.name}
			</h1>
		{/if}
	</nav>

	{#if group && !currentFolder}
		<span class="hidden font-mono text-[11px] text-ink-faint tabular-nums md:inline" title="Group storage">
			{formatBytes(group.used_bytes)}{group.quota_bytes !== null ? ` of ${formatBytes(group.quota_bytes)}` : ''}
		</span>
		<a
			href={groupTrashHref(group.id)}
			class="rounded-md p-1.5 text-ink-muted hover:bg-subtle hover:text-ink"
			aria-label="Group trash"
			title="Group trash"
		>
			<IconTrash class="size-4" />
		</a>
		<a
			href={groupSettingsHref(group.id)}
			class="rounded-md p-1.5 text-ink-muted hover:bg-subtle hover:text-ink"
			aria-label="Group settings"
			title="Group settings"
		>
			<IconGear class="size-4" />
		</a>
	{/if}
	<div class="relative hidden sm:block">
		<IconFunnel class="pointer-events-none absolute top-1/2 left-2 size-3.5 -translate-y-1/2 text-ink-faint" />
		<input
			bind:this={filterInput}
			bind:value={filterText}
			type="search"
			placeholder="Filter this folder"
			aria-label="Filter items in this folder"
			class="h-7 w-44 rounded-md border border-line bg-surface pr-2 pl-7 text-[12px] outline-none placeholder:text-ink-faint focus:border-accent lg:w-52"
			onkeydown={(event) => {
				if (event.key === 'Escape') {
					filterText = '';
					filterInput?.blur();
				}
			}}
		/>
	</div>
	<SortMenu />
	<ViewToggle />
</div>
