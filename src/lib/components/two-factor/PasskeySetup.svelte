<script lang="ts">
	import { errorMessage } from '$lib/api/client';
	import { registerPasskey, type RegisteredPasskey } from '$lib/api/passkeys';
	import { PasskeyCancelledError } from '$lib/passkeys/webauthn';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		onadded: (registered: RegisteredPasskey) => void;
		oncancel?: () => void;
	};

	let { onadded, oncancel }: Props = $props();

	let name = $state('');
	let formError = $state('');
	let isWorking = $state(false);

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		isWorking = true;
		formError = '';
		try {
			onadded(await registerPasskey(name));
		} catch (error) {
			if (!(error instanceof PasskeyCancelledError)) {
				formError = errorMessage(error);
			}
		} finally {
			isWorking = false;
		}
	}
</script>

<form class="space-y-2" onsubmit={handleSubmit}>
	<FormField label="Passkey name" hint="So you can tell your passkeys apart, for example Work laptop">
		<input bind:value={name} required maxlength="64" class={INPUT_CLASS} />
	</FormField>
	{#if formError}
		<FormError message={formError} />
	{/if}
	<div class="flex justify-end gap-1.5">
		{#if oncancel}
			<Button onclick={oncancel}>Cancel</Button>
		{/if}
		<Button type="submit" variant="primary" disabled={isWorking}>
			{isWorking ? 'Waiting for passkey...' : 'Create passkey'}
		</Button>
	</div>
</form>
