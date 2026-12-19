<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		title?: string;
		description?: string;
		children: Snippet;
	};

	let { title, description, children }: Props = $props();
</script>

<section class="mb-3 rounded-md border border-line bg-surface" aria-label={title}>
	{#if title}
		<header class="px-3.5 pt-3">
			<h3 class="text-[13px] font-semibold">{title}</h3>
			{#if description}
				<p class="text-xs text-ink-faint">{description}</p>
			{/if}
		</header>
	{/if}
	<div class="p-1.5">
		{@render children()}
	</div>
</section>
