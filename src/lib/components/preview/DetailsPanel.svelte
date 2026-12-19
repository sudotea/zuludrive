<script lang="ts">
	import type { NodeView } from '$lib/api/nodes';
	import { formatBytes, formatDateTime } from '$lib/format';
	import CommentsPanel from '$lib/components/comments/CommentsPanel.svelte';

	let { file, showComments = false }: { file: NodeView; showComments?: boolean } = $props();

	const rows = $derived([
		['Name', file.name],
		['Type', file.mime ?? 'Unknown'],
		['Size', `${formatBytes(file.size_bytes)} (${file.size_bytes.toLocaleString()} bytes)`],
		['Modified', formatDateTime(file.updated_at)],
		['Created', formatDateTime(file.created_at)]
	]);
</script>

<aside class="w-full shrink-0 overflow-y-auto rounded-md bg-surface p-4 text-ink sm:w-72" aria-label="File details">
	<h2 class="mb-3 text-[13px] font-semibold">Details</h2>
	<dl class="space-y-2.5">
		{#each rows as [label, value] (label)}
			<div>
				<dt class="text-[11px] text-ink-faint">{label}</dt>
				<dd class="font-mono text-[12px] break-all">{value}</dd>
			</div>
		{/each}
	</dl>
	{#if showComments}
		<h2 class="mt-5 mb-3 text-[13px] font-semibold">Comments</h2>
		<CommentsPanel item={file} />
	{/if}
</aside>
