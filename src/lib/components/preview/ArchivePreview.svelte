<script lang="ts">
	import IconFile from '~icons/ph/file';
	import IconFolder from '~icons/ph/folder-simple';
	import { errorMessage } from '$lib/api/client';
	import type { ArchiveContents, NodeView } from '$lib/api/nodes';
	import type { PreviewSource } from '$lib/files/preview-sources';
	import { formatBytes } from '$lib/format';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	let { file, source }: { file: NodeView; source: PreviewSource } = $props();

	let contents = $state<ArchiveContents | null>(null);
	let loadError = $state('');
	let filter = $state('');

	$effect(() => {
		const currentFile = file;
		let isCurrent = true;
		contents = null;
		loadError = '';
		filter = '';
		source
			.archiveContents(currentFile)
			.then((loaded) => {
				if (isCurrent) contents = loaded;
			})
			.catch((error: unknown) => {
				if (isCurrent) loadError = errorMessage(error);
			});
		return () => {
			isCurrent = false;
		};
	});

	const visibleEntries = $derived.by(() => {
		const query = filter.trim().toLowerCase();
		const entries = contents?.entries ?? [];
		return query ? entries.filter((entry) => entry.path.toLowerCase().includes(query)) : entries;
	});
	const fileCount = $derived(contents?.entries.filter((entry) => !entry.is_folder).length ?? 0);
	const totalSize = $derived(contents?.entries.reduce((sum, entry) => sum + entry.size_bytes, 0) ?? 0);

	function depthOf(path: string): number {
		return path.split('/').length - 1;
	}

	function nameOf(path: string): string {
		return path.split('/').pop() ?? path;
	}
</script>

<div class="flex size-full max-w-3xl flex-col overflow-hidden rounded-md bg-surface text-ink">
	{#if loadError}
		<p class="m-auto p-4 text-ink-muted">{loadError}</p>
	{:else if !contents}
		<p class="m-auto p-4 text-ink-faint">Reading archive...</p>
	{:else}
		<div class="flex shrink-0 flex-wrap items-center gap-2 p-2.5">
			<input bind:value={filter} placeholder="Filter files" class="{INPUT_CLASS} max-w-xs flex-1" />
			<p class="font-mono text-[11px] text-ink-faint">
				{fileCount.toLocaleString()} files, {formatBytes(totalSize)} unpacked
			</p>
		</div>
		<ul class="min-h-0 flex-1 overflow-y-auto px-1.5 pb-2">
			{#each visibleEntries as entry (entry.path)}
				<li
					class="flex items-center gap-2 rounded-sm py-0.5 pr-2 hover:bg-subtle"
					style="padding-left: {(filter ? 0 : depthOf(entry.path)) * 16 + 8}px"
				>
					{#if entry.is_folder}
						<IconFolder class="size-4 shrink-0 text-accent" />
					{:else}
						<IconFile class="size-4 shrink-0 text-ink-faint" />
					{/if}
					<span class="min-w-0 flex-1 truncate" title={entry.path}>{filter ? entry.path : nameOf(entry.path)}</span>
					{#if !entry.is_folder}
						<span class="shrink-0 font-mono text-[11px] text-ink-faint tabular-nums">{formatBytes(entry.size_bytes)}</span>
					{/if}
				</li>
			{/each}
		</ul>
		{#if contents.is_truncated}
			<p class="shrink-0 bg-subtle px-3 py-1.5 text-xs text-ink-muted">
				Showing {contents.entries.length.toLocaleString()} of {contents.total_entries.toLocaleString()} entries
			</p>
		{/if}
	{/if}
</div>
