<script lang="ts">
	import IconEnvelope from '~icons/ph/envelope-simple-duotone';
	import { errorMessage } from '$lib/api/client';
	import { requestPasswordReset } from '$lib/api/password-reset';
	import AuthCard from '$lib/components/AuthCard.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import TextField from '$lib/components/ui/TextField.svelte';

	let email = $state('');
	let submitError = $state('');
	let isSubmitting = $state(false);
	let wasSent = $state(false);

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		isSubmitting = true;
		submitError = '';
		try {
			await requestPasswordReset(email);
			wasSent = true;
		} catch (error) {
			submitError = errorMessage(error);
		} finally {
			isSubmitting = false;
		}
	}
</script>

<PageHead title="Forgot password" description="Get a link to choose a new password" />

{#if wasSent}
	<AuthCard title="Check your email">
		<div class="flex flex-col items-center gap-3 text-center">
			<IconEnvelope class="size-10 text-accent" />
			<p class="text-ink-muted">
				If an account uses <span class="font-medium text-ink">{email}</span>, a link to choose a new password is on its way. It
				expires in one hour.
			</p>
			<a href="/login" class="text-xs text-accent hover:underline">Back to sign in</a>
		</div>
	</AuthCard>
{:else}
	<AuthCard title="Forgot password" description="Enter your email and we will send you a link to choose a new password.">
		<form class="flex flex-col gap-3" onsubmit={handleSubmit}>
			<TextField label="Email" type="email" autocomplete="username" required bind:value={email} />
			{#if submitError}
				<FormError message={submitError} />
			{/if}
			<Button type="submit" variant="primary" class="h-8" disabled={isSubmitting}>
				{isSubmitting ? 'Sending...' : 'Send reset link'}
			</Button>
			<a href="/login" class="text-center text-xs text-ink-faint hover:text-ink hover:underline">Back to sign in</a>
		</form>
	</AuthCard>
{/if}
