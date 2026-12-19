<script lang="ts">
	import type { StoragePart } from '$lib/files/categories';
	import { formatBytes } from '$lib/format';

	let { parts, scaleBytes }: { parts: StoragePart[]; scaleBytes: number } = $props();
</script>

<div class="flex h-2.5 gap-px overflow-hidden rounded-sm bg-subtle">
	{#each parts as part (part.key)}
		<div class={part.barColor} style="width: {Math.max((part.bytes / Math.max(scaleBytes, 1)) * 100, 0.5)}%" title="{part.label}: {formatBytes(part.bytes)}"></div>
	{/each}
</div>
{#if parts.length > 0}
	<ul class="mt-3 flex flex-wrap gap-x-4 gap-y-1.5 text-xs" aria-label="Storage by type">
		{#each parts as part (part.key)}
			<li class="flex items-center gap-1.5">
				<span class="size-2.5 shrink-0 rounded-xs {part.barColor}"></span>
				<span class="text-ink-muted">{part.label}</span>
				<span class="font-mono text-ink tabular-nums">{formatBytes(part.bytes)}</span>
			</li>
		{/each}
	</ul>
{/if}
