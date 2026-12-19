<script lang="ts">
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import Button from './Button.svelte';
	import Dialog from './Dialog.svelte';

	const pending = $derived(confirmations.pending);
</script>

<Dialog open={pending !== null} title={pending?.title ?? ''} onclose={() => confirmations.answer(false)}>
	<p class="text-ink-muted">{pending?.message}</p>

	{#snippet footer()}
		<Button onclick={() => confirmations.answer(false)}>Cancel</Button>
		<Button variant={pending?.danger ? 'danger' : 'primary'} onclick={() => confirmations.answer(true)}>
			{pending?.confirmLabel}
		</Button>
	{/snippet}
</Dialog>
