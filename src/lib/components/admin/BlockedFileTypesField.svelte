<script lang="ts">
	import FormField from '$lib/components/ui/FormField.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	let { value = $bindable() }: { value: string } = $props();

	const SUGGESTED = 'exe, msi, bat, cmd, com, scr, ps1, vbs, js, jar, docm, xlsm, pptm';

	function useSuggested() {
		value = SUGGESTED;
	}
</script>

<FormField
	label="Blocked file types"
	hint="File extensions separated by commas. Files with these endings cannot be uploaded, or renamed or copied to them. Leave empty to allow every type"
>
	<input bind:value placeholder="exe, bat, docm" class={INPUT_CLASS} />
</FormField>
<button type="button" class="text-[12px] text-accent hover:underline" onclick={useSuggested}>
	Use a suggested list of programs, scripts and Office files with macros
</button>
