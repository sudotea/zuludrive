<script lang="ts">
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import TextField from '$lib/components/ui/TextField.svelte';

	type Props = {
		open: boolean;
		title: string;
		initialName?: string;
		submitLabel: string;
		onsubmit: (name: string) => Promise<void>;
		onclose: () => void;
	};

	let { open, title, initialName = '', submitLabel, onsubmit, onclose }: Props = $props();

	let name = $state('');
	let formError = $state('');
	let isSaving = $state(false);

	$effect(() => {
		if (open) {
			name = initialName;
			formError = '';
		}
	});

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (!name.trim()) return;
		isSaving = true;
		formError = '';
		try {
			await onsubmit(name);
			onclose();
		} catch (error) {
			formError = error instanceof Error ? error.message : 'This could not be saved';
		} finally {
			isSaving = false;
		}
	}
</script>

<Dialog {open} {title} {onclose}>
	<form id="encrypted-name-form" class="flex flex-col gap-3" onsubmit={handleSubmit}>
		<TextField label="Name" bind:value={name} required autocomplete="off" />
		{#if formError}
			<FormError message={formError} />
		{/if}
	</form>
	{#snippet footer()}
		<Button onclick={onclose}>Cancel</Button>
		<Button type="submit" form="encrypted-name-form" variant="primary" disabled={isSaving || !name.trim()}>
			{isSaving ? 'Saving...' : submitLabel}
		</Button>
	{/snippet}
</Dialog>
