<script lang="ts">
	import { site } from '$lib/stores/site.svelte';

	type Size = 'small' | 'medium' | 'large';

	let { size = 'medium', imageUrl }: { size?: Size; imageUrl?: string | null } = $props();

	const sizeClasses: Record<Size, string> = {
		small: 'text-sm',
		medium: 'text-lg',
		large: 'text-3xl'
	};

	const imageClasses: Record<Size, string> = {
		small: 'h-5 max-w-28',
		medium: 'h-7 max-w-40',
		large: 'h-14 max-w-64'
	};

	const customLogo = $derived(imageUrl === undefined ? site.logoUrl : imageUrl);
</script>

{#if customLogo}
	<img src={customLogo} alt={site.name} class="w-auto object-contain select-none {imageClasses[size]}" draggable="false" />
{:else}
	<span
		class="inline-flex items-baseline font-mono leading-none font-bold tracking-[-0.1em] whitespace-nowrap select-none {sizeClasses[
			size
		]}"
		role="img"
		aria-label={site.name}
	>
		<span class="text-ink">Z:</span><span class="text-accent">//</span><span
			class="ml-[0.15em] text-accent motion-safe:animate-cursor"
			aria-hidden="true">_</span
		>
	</span>
{/if}
