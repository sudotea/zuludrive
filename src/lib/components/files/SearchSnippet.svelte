<script lang="ts">
	import { snippetParts } from '$lib/files/snippet';

	let { snippet, class: className = '' }: { snippet: string; class?: string } = $props();

	const parts = $derived(snippetParts(snippet));
</script>

<span class="block truncate text-xs text-ink-faint {className}">
	{#each parts as part, index (index)}
		{#if part.isMatch}
			<mark class="rounded-sm bg-accent-soft px-0.5 text-accent">{part.text}</mark>
		{:else}
			{part.text}
		{/if}
	{/each}
</span>
