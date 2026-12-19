<script lang="ts">
	import { goto } from '$app/navigation';
	import { errorMessage } from '$lib/api/client';
	import { completeSetup } from '$lib/api/setup';
	import { session } from '$lib/stores/session.svelte';
	import AuthCard from '$lib/components/AuthCard.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import TextField from '$lib/components/ui/TextField.svelte';

	const MIN_PASSWORD_CHARACTERS = 10;

	let displayName = $state('');
	let email = $state('');
	let password = $state('');
	let passwordConfirmation = $state('');
	let submitError = $state('');
	let isSubmitting = $state(false);

	function validateForm(): string {
		if (password.length < MIN_PASSWORD_CHARACTERS) {
			return `Password must be at least ${MIN_PASSWORD_CHARACTERS} characters`;
		}
		if (password !== passwordConfirmation) {
			return 'Passwords do not match';
		}
		return '';
	}

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		submitError = validateForm();
		if (submitError) {
			return;
		}

		isSubmitting = true;
		try {
			const createdSession = await completeSetup({
				email,
				display_name: displayName,
				password
			});
			session.apply(createdSession);
			await goto('/', { replaceState: true });
		} catch (error) {
			submitError = errorMessage(error);
		} finally {
			isSubmitting = false;
		}
	}
	import PageHead from '$lib/components/PageHead.svelte';
</script>

<PageHead title={'Set up'} description={'Create the first admin account'} />

<AuthCard
	title="Create your account"
	description="This server has no users yet. The first account becomes the admin."
>
	<form class="flex flex-col gap-3" onsubmit={handleSubmit}>
		<TextField label="Display name" autocomplete="name" bind:value={displayName} />
		<TextField label="Email" type="email" autocomplete="username" required bind:value={email} />
		<TextField
			label="Password"
			type="password"
			autocomplete="new-password"
			hint="At least {MIN_PASSWORD_CHARACTERS} characters"
			required
			bind:value={password}
		/>
		<TextField
			label="Confirm password"
			type="password"
			autocomplete="new-password"
			required
			bind:value={passwordConfirmation}
		/>
		{#if submitError}
			<FormError message={submitError} />
		{/if}
		<Button type="submit" variant="primary" disabled={isSubmitting}>
			{isSubmitting ? 'Creating account...' : 'Create account'}
		</Button>
	</form>
</AuthCard>
