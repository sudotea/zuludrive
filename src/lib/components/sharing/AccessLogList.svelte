<script lang="ts">
	import { onMount } from 'svelte';
	import { errorMessage } from '$lib/api/client';
	import { ACCESS_ACTION_LABELS, fetchAccessLog, type AccessLogEntry } from '$lib/api/shares';
	import { formatDateTime } from '$lib/format';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	let { shareId }: { shareId: string } = $props();

	let entries = $state<AccessLogEntry[]>([]);
	let isLoading = $state(true);
	let loadError = $state('');

	onMount(async () => {
		try {
			entries = await fetchAccessLog(shareId);
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	});
</script>

<div class="mt-1.5 rounded-sm bg-subtle/60 px-2 py-1.5">
	{#if isLoading}
		<Skeleton class="h-3 w-40" />
	{:else if loadError}
		<p class="text-xs text-danger">{loadError}</p>
	{:else if entries.length === 0}
		<p class="text-xs text-ink-faint">Nobody has opened this link yet</p>
	{:else}
		<ul class="max-h-40 space-y-1 overflow-y-auto">
			{#each entries as entry, index (index)}
				<li class="flex gap-2 text-xs">
					<span class="shrink-0 font-mono text-[10px] text-ink-faint">{formatDateTime(entry.created_at)}</span>
					<span class="min-w-0 flex-1 truncate {entry.action === 'unlock_failed' ? 'text-danger' : ''}">
						{ACCESS_ACTION_LABELS[entry.action] ?? entry.action}{entry.node_name ? ` ${entry.node_name}` : ''}{entry.uploader_name
							? ` by ${entry.uploader_name}`
							: ''}
					</span>
					<span class="shrink-0 font-mono text-[10px] text-ink-faint">{entry.client_ip ?? ''}</span>
				</li>
			{/each}
		</ul>
	{/if}
</div>
