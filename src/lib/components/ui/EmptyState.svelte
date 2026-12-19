<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { IconComponent } from '$lib/files/menu';

	type Props = {
		icon: IconComponent;
		title: string;
		description?: string;
		actions?: Snippet;
		oncontextmenu?: (event: MouseEvent) => void;
	};

	let { icon: Icon, title, description, actions, oncontextmenu }: Props = $props();
</script>

<div
	role="presentation"
	class="flex h-full flex-col items-center justify-center px-6 pb-12 text-center"
	{oncontextmenu}
>
	<div class="relative mb-4">
		<div class="absolute inset-0 -m-3 rounded-md bg-accent-soft/50"></div>
		<span
			class="relative flex size-14 items-center justify-center rounded-md border border-accent/15 bg-accent-soft text-accent"
		>
			<Icon class="size-8" />
		</span>
	</div>
	<p class="text-base font-semibold tracking-tight">{title}</p>
	{#if description}
		<p class="mt-1.5 max-w-sm text-balance text-ink-faint">{description}</p>
	{/if}
	{#if actions}
		<div class="mt-4 flex flex-wrap justify-center gap-2">
			{@render actions()}
		</div>
	{/if}
</div>
