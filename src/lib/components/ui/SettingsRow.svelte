<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		label: string;
		hint?: string;
		children: Snippet;
	};

	let { label, hint, children }: Props = $props();
</script>

<div class="flex flex-col gap-2 rounded-sm px-2 py-2 sm:flex-row sm:items-center sm:justify-between sm:gap-6">
	<div class="min-w-0">
		<p class="font-medium">{label}</p>
		{#if hint}
			<p class="text-xs text-ink-faint">{hint}</p>
		{/if}
	</div>
	<div class="shrink-0">
		{@render children()}
	</div>
</div>
