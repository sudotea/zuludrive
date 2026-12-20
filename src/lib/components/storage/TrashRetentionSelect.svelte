<script lang="ts">
	import { daysLabel, retentionChoices } from '$lib/files/trash-retention';
	import { site } from '$lib/stores/site.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		days: number | null;
		disabled?: boolean;
		onselect: (days: number | null) => void;
	};

	let { days, disabled = false, onselect }: Props = $props();

	const SERVER_VALUE = 'server';

	const serverDays = $derived(site.trashRetentionDays);
	const choices = $derived(retentionChoices(serverDays));
	const isAboveServerLimit = $derived(days !== null && !choices.includes(days));

	function handleChange(event: Event) {
		const value = (event.currentTarget as HTMLSelectElement).value;
		onselect(value === SERVER_VALUE ? null : Number(value));
	}
</script>

<select
	value={days === null || isAboveServerLimit ? SERVER_VALUE : String(days)}
	{disabled}
	class="{INPUT_CLASS} w-auto"
	aria-label="Empty trash automatically"
	onchange={handleChange}
>
	<option value={SERVER_VALUE}>{serverDays === null ? 'Never' : `After ${daysLabel(serverDays)} (server setting)`}</option>
	{#each choices as choice (choice)}
		<option value={String(choice)}>After {daysLabel(choice)}</option>
	{/each}
</select>
