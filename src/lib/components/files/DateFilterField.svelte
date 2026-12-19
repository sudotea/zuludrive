<script lang="ts">
	import FormField from '$lib/components/ui/FormField.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		label: string;
		value: string;
		presets: { value: string; label: string }[];
	};

	let { label, value = $bindable(), presets }: Props = $props();

	const CUSTOM = 'custom';
	const RANGE_PATTERN = /^(\d{4}-\d{2}-\d{2})?\.\.(\d{4}-\d{2}-\d{2})?$/;

	function initialChoice(): string {
		return value === '' || presets.some((preset) => preset.value === value) ? value : CUSTOM;
	}

	function initialRangePart(index: 1 | 2): string {
		return value.match(RANGE_PATTERN)?.[index] ?? '';
	}

	let choice = $state(initialChoice());
	let from = $state(initialRangePart(1));
	let to = $state(initialRangePart(2));

	$effect(() => {
		if (choice !== CUSTOM) {
			value = choice;
		} else {
			value = from || to ? `${from}..${to}` : '';
		}
	});
</script>

<FormField {label}>
	<div class="flex flex-col gap-1.5">
		<select bind:value={choice} class={INPUT_CLASS}>
			<option value="">Any time</option>
			{#each presets as preset (preset.value)}
				<option value={preset.value}>{preset.label}</option>
			{/each}
			<option value={CUSTOM}>Custom dates</option>
		</select>
		{#if choice === CUSTOM}
			<div class="grid grid-cols-2 gap-1.5">
				<input type="date" bind:value={from} aria-label="{label} from" class={INPUT_CLASS} />
				<input type="date" bind:value={to} aria-label="{label} to" class={INPUT_CLASS} />
			</div>
		{/if}
	</div>
</FormField>
