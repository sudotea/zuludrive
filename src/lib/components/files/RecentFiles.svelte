<script lang="ts">
	import { onMount } from 'svelte';
	import { fetchRecent, type NodeView } from '$lib/api/nodes';
	import { openItem } from '$lib/files/item-actions';
	import { formatTimestamp } from '$lib/format';
	import Thumbnail from './Thumbnail.svelte';

	const RECENT_COUNT = 8;

	let recent = $state<NodeView[]>([]);

	onMount(async () => {
		try {
			recent = (await fetchRecent()).slice(0, RECENT_COUNT);
		} catch {
			recent = [];
		}
	});
</script>

{#if recent.length > 0}
	<section class="mb-4" aria-label="Recent files">
		<h2 class="mt-2 mb-1.5 px-0.5 text-[11px] font-medium text-ink-faint">Recent</h2>
		<ul class="-mx-0.5 flex snap-x gap-2 overflow-x-auto px-0.5 pb-1.5">
			{#each recent as file (file.id)}
				<li class="w-52 shrink-0 snap-start sm:w-60">
					<button
						type="button"
						class="flex w-full items-center gap-2.5 rounded-md border border-line bg-surface p-1.5 text-left hover:border-line-strong hover:bg-subtle focus-visible:border-accent focus-visible:outline-none"
						title={file.name}
						onclick={() => openItem(file, recent)}
					>
						<span class="relative flex size-10 shrink-0 items-center justify-center overflow-hidden rounded-sm bg-subtle/70">
							<Thumbnail {file} compact />
						</span>
						<span class="min-w-0 flex-1">
							<span class="block truncate text-[13px] font-medium" translate="no">{file.name}</span>
							<span class="block truncate font-mono text-[10px] text-ink-faint" translate="no">
								{formatTimestamp(file.updated_at)}
							</span>
						</span>
					</button>
				</li>
			{/each}
		</ul>
	</section>
{/if}
