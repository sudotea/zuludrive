<script lang="ts">
	import type { TagView } from '$lib/api/nodes';
	import { swatch } from '$lib/groups/appearance';

	let { tags = [], limit = 2 }: { tags?: TagView[]; limit?: number } = $props();

	const shown = $derived(tags.slice(0, limit));
	const hiddenCount = $derived(Math.max(0, tags.length - limit));
</script>

{#if tags.length > 0}
	<span class="flex shrink-0 items-center gap-1" title={tags.map((tag) => tag.name).join(', ')}>
		{#each shown as tag (tag.id)}
			<span
				class="flex max-w-24 items-center gap-1 rounded-sm px-1.5 py-px text-[10px] font-medium"
				style="background-color: color-mix(in srgb, {swatch(tag.color)} 16%, transparent); color: {swatch(tag.color)}"
			>
				<span class="size-1.5 shrink-0 rounded-full" style="background-color: {swatch(tag.color)}"></span>
				<span class="truncate">{tag.name}</span>
			</span>
		{/each}
		{#if hiddenCount > 0}
			<span class="font-mono text-[10px] text-ink-faint">+{hiddenCount}</span>
		{/if}
	</span>
{/if}
