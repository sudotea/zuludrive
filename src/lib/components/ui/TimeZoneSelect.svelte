<script lang="ts">
	import { INPUT_CLASS } from './input-styles';

	type Props = {
		value: string;
		emptyLabel: string;
	};

	let { value = $bindable(), emptyLabel }: Props = $props();

	function availableTimeZones(): string[] {
		try {
			return Intl.supportedValuesOf('timeZone');
		} catch {
			return ['UTC'];
		}
	}

	const timeZones = availableTimeZones();
	const listedTimeZones = $derived(value && !timeZones.includes(value) ? [value, ...timeZones] : timeZones);

	function readableName(timeZone: string): string {
		return timeZone.replaceAll('_', ' ').replaceAll('/', ' / ');
	}
</script>

<select bind:value class={INPUT_CLASS} aria-label="Time zone">
	<option value="">{emptyLabel}</option>
	{#each listedTimeZones as timeZone (timeZone)}
		<option value={timeZone}>{readableName(timeZone)}</option>
	{/each}
</select>
