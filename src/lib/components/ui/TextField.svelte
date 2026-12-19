<script lang="ts">
	import type { HTMLInputAttributes } from 'svelte/elements';

	type Props = Omit<HTMLInputAttributes, 'value'> & {
		label: string;
		hint?: string;
		value?: string;
	};

	let { label, hint, value = $bindable(''), ...rest }: Props = $props();

	const inputId = $props.id();
</script>

<div class="flex flex-col gap-1.5">
	<label for={inputId} class="text-xs font-medium text-ink-muted">{label}</label>
	<input
		id={inputId}
		bind:value
		class="h-9 rounded-md border border-line-strong bg-field px-2.5 text-ink outline-none placeholder:text-ink-faint focus:border-accent focus:bg-surface focus:ring-2 focus:ring-accent-soft"
		{...rest}
	/>
	{#if hint}
		<p class="text-xs text-ink-faint">{hint}</p>
	{/if}
</div>
