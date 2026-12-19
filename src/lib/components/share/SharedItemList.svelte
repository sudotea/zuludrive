<script lang="ts">
	import IconDownload from '~icons/ph/download-simple';
	import type { NodeView } from '$lib/api/nodes';
	import { sharedFileUrl } from '$lib/api/shares';
	import { formatBytes, formatTimestamp } from '$lib/format';
	import FileIcon from '$lib/components/files/FileIcon.svelte';

	const GRID_COLUMNS = 'grid-cols-[minmax(0,1fr)_auto] sm:grid-cols-[minmax(0,1fr)_8rem_5rem_auto]';

	type Props = {
		token: string;
		items: NodeView[];
		canDownload: boolean;
		onopenfolder: (folderId: string) => void;
		onopenfile: (file: NodeView) => void;
	};

	let { token, items, canDownload, onopenfolder, onopenfile }: Props = $props();

	const actionClass = 'rounded-sm p-1 text-ink-faint hover:bg-subtle hover:text-ink';
</script>

<div class="grid {GRID_COLUMNS} gap-3 py-1.5 pr-1 pl-2 text-[11px] font-medium text-ink-faint">
	<span>Name</span>
	<span class="hidden sm:block">Modified</span>
	<span class="hidden text-right sm:block">Size</span>
	<span class="w-14"></span>
</div>

<ul>
	{#each items as item (item.id)}
		<li class="grid {GRID_COLUMNS} items-center gap-3 rounded-sm py-1 pr-1 pl-2 hover:bg-subtle">
			{#if item.kind === 'folder'}
				<button
					type="button"
					class="flex min-w-0 items-center gap-2 text-left"
					onclick={() => onopenfolder(item.id)}
				>
					<FileIcon category="folder" />
					<span class="truncate hover:underline">{item.name}</span>
				</button>
			{:else}
				<button type="button" class="flex min-w-0 items-center gap-2 text-left" onclick={() => onopenfile(item)}>
					<FileIcon category={item.category} />
					<span class="truncate hover:underline">{item.name}</span>
				</button>
			{/if}
			<span class="hidden font-mono text-[11px] text-ink-faint sm:block">{formatTimestamp(item.updated_at)}</span>
			<span class="hidden text-right font-mono text-[11px] text-ink-faint tabular-nums sm:block">
				{item.kind === 'folder' ? '-' : formatBytes(item.size_bytes)}
			</span>
			<span class="flex w-14 justify-end gap-0.5">
				{#if item.kind === 'file' && canDownload}
					<a
						class={actionClass}
						href={sharedFileUrl(token, item.id)}
						download={item.name}
						aria-label="Download {item.name}"
						title="Download"
					>
						<IconDownload class="size-4" />
					</a>
				{/if}
			</span>
		</li>
	{/each}
</ul>
