<script lang="ts">
	import { goto } from '$app/navigation';
	import { errorMessage } from '$lib/api/client';
	import type { NewAccountDetails } from '$lib/api/invites';
	import type { SessionResponse } from '$lib/api/session';
	import { session } from '$lib/stores/session.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import TextField from '$lib/components/ui/TextField.svelte';

	type Props = {
		fixedEmail?: string | null;
		submitLabel: string;
		onsubmit: (details: NewAccountDetails) => Promise<SessionResponse>;
	};

	let { fixedEmail = null, submitLabel, onsubmit }: Props = $props();

	let displayName = $state('');
	let email = $state('');
	let password = $state('');
	let confirmPassword = $state('');
	let submitError = $state('');
	let isSubmitting = $state(false);

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (password !== confirmPassword) {
			submitError = 'Passwords do not match';
			return;
		}
		isSubmitting = true;
		submitError = '';
		try {
			session.apply(await onsubmit({ display_name: displayName, email: fixedEmail ?? email, password }));
			await goto('/', { replaceState: true });
		} catch (error) {
			submitError = errorMessage(error);
		} finally {
			isSubmitting = false;
		}
	}
</script>

<form class="flex flex-col gap-3" onsubmit={handleSubmit}>
	<TextField label="Your name" autocomplete="name" required bind:value={displayName} />
	{#if fixedEmail}
		<TextField label="Email" type="email" value={fixedEmail} readonly disabled />
	{:else}
		<TextField label="Email" type="email" autocomplete="email" required bind:value={email} />
	{/if}
	<TextField label="Password" hint="At least 10 characters" type="password" autocomplete="new-password" required bind:value={password} />
	<TextField label="Confirm password" type="password" autocomplete="new-password" required bind:value={confirmPassword} />
	{#if submitError}
		<FormError message={submitError} />
	{/if}
	<Button type="submit" variant="primary" class="h-8" disabled={isSubmitting}>
		{isSubmitting ? 'Creating account...' : submitLabel}
	</Button>
</form>
