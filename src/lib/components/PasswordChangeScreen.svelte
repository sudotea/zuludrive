<script lang="ts">
	import { goto } from '$app/navigation';
	import { errorMessage } from '$lib/api/client';
	import { changePassword } from '$lib/api/me';
	import { session } from '$lib/stores/session.svelte';
	import AuthCard from '$lib/components/AuthCard.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import TextField from '$lib/components/ui/TextField.svelte';

	let currentPassword = $state('');
	let newPassword = $state('');
	let confirmPassword = $state('');
	let formError = $state('');
	let isSaving = $state(false);

	const isExpired = $derived(session.passwordExpired);
	const currentLabel = $derived(isExpired ? 'Current password' : 'Temporary password');
	const description = $derived(
		isExpired
			? 'Your password has expired. Choose a new one before you continue.'
			: 'An admin reset your password. Pick your own before you continue.'
	);

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (newPassword !== confirmPassword) {
			formError = 'New passwords do not match';
			return;
		}
		if (newPassword === currentPassword) {
			formError = `Choose a password that is different from the ${currentLabel.toLowerCase()}`;
			return;
		}
		isSaving = true;
		formError = '';
		try {
			await changePassword(currentPassword, newPassword);
			session.passwordChanged();
			await session.load();
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isSaving = false;
		}
	}

	async function handleSignOut() {
		await session.signOut();
		await goto('/login', { replaceState: true });
	}
</script>

<AuthCard title="Choose a new password" {description}>
	<form class="flex flex-col gap-3" onsubmit={handleSubmit}>
		<TextField label={currentLabel} type="password" autocomplete="current-password" required bind:value={currentPassword} />
		<TextField
			label="New password"
			hint="At least 10 characters"
			type="password"
			autocomplete="new-password"
			required
			bind:value={newPassword}
		/>
		<TextField label="Confirm new password" type="password" autocomplete="new-password" required bind:value={confirmPassword} />
		{#if formError}
			<FormError message={formError} />
		{/if}
		<Button type="submit" variant="primary" class="h-8" disabled={isSaving}>
			{isSaving ? 'Saving...' : 'Save and continue'}
		</Button>
	</form>
	<div class="mt-4 text-center">
		<button type="button" class="text-xs text-ink-faint hover:text-ink hover:underline" onclick={handleSignOut}>Sign out instead</button>
	</div>
</AuthCard>
