<script lang="ts">
	import { errorMessage } from '$lib/api/client';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';

	type Props = {
		open: boolean;
		title: string;
		submitLabel: string;
		initialValue: string;
		onsubmit: (name: string) => Promise<void>;
		onclose: () => void;
	};

	let { open, title, submitLabel, initialValue, onsubmit, onclose }: Props = $props();

	let name = $state('');
	let submitError = $state('');
	let isSubmitting = $state(false);

	$effect.pre(() => {
		if (open) {
			name = initialValue;
			submitError = '';
		}
	});

	function focusNameStem(input: HTMLInputElement) {
		requestAnimationFrame(() => {
			input.focus();
			const extensionStart = input.value.lastIndexOf('.');
			input.setSelectionRange(0, extensionStart > 0 ? extensionStart : input.value.length);
		});
	}

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (!name.trim()) {
			submitError = 'Name cannot be empty';
			return;
		}

		isSubmitting = true;
		submitError = '';
		try {
			await onsubmit(name);
			onclose();
		} catch (error) {
			submitError = errorMessage(error);
		} finally {
			isSubmitting = false;
		}
	}
</script>

<Dialog {open} {title} {onclose}>
	<form id="name-dialog-form" class="flex flex-col gap-3" onsubmit={handleSubmit}>
		<input
			use:focusNameStem
			bind:value={name}
			aria-label="Name"
			class="h-9 rounded-md border border-line-strong bg-field px-2.5 text-ink outline-none focus:border-accent focus:bg-surface focus:ring-2 focus:ring-accent-soft"
		/>
		{#if submitError}
			<FormError message={submitError} />
		{/if}
	</form>

	{#snippet footer()}
		<Button onclick={onclose} disabled={isSubmitting}>Cancel</Button>
		<Button type="submit" form="name-dialog-form" variant="primary" disabled={isSubmitting}>
			{submitLabel}
		</Button>
	{/snippet}
</Dialog>
