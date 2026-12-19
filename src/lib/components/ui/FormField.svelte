<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		label: string;
		hint?: string;
		children: Snippet;
	};

	let { label, hint, children }: Props = $props();
</script>

<label class="flex flex-col gap-1">
	<span class="text-xs font-medium text-ink-muted">{label}</span>
	{@render children()}
	{#if hint}
		<span class="text-[11px] text-ink-faint">{hint}</span>
	{/if}
</label>
