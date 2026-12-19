<script lang="ts">
	import IconCheck from '~icons/ph/check-bold';
	import { COLOR_SWATCHES } from '$lib/groups/appearance';

	type Props = {
		value: string | null;
		onchange: (color: string | null) => void;
		allowNone?: boolean;
	};

	let { value, onchange, allowNone = false }: Props = $props();
</script>

<div class="flex flex-wrap gap-1.5" role="radiogroup" aria-label="Color">
	{#if allowNone}
		<button
			type="button"
			role="radio"
			aria-checked={value === null}
			aria-label="No color"
			title="No color"
			class="flex size-7 items-center justify-center rounded-md border border-line-strong bg-surface text-ink-faint {value === null
				? 'ring-2 ring-ink ring-offset-2 ring-offset-surface'
				: 'hover:bg-subtle'}"
			onclick={() => onchange(null)}
		>
			<span class="block h-px w-4 rotate-45 bg-current"></span>
		</button>
	{/if}
	{#each Object.entries(COLOR_SWATCHES) as [name, hex] (name)}
		{@const isActive = value === name}
		<button
			type="button"
			role="radio"
			aria-checked={isActive}
			aria-label={name}
			title={name}
			class="flex size-7 items-center justify-center rounded-md text-white {isActive
				? 'ring-2 ring-ink ring-offset-2 ring-offset-surface'
				: 'hover:opacity-80'}"
			style="background-color: {hex}"
			onclick={() => onchange(name)}
		>
			{#if isActive}
				<IconCheck class="size-3.5" />
			{/if}
		</button>
	{/each}
</div>
