<script lang="ts">
	import { onMount } from 'svelte';
	import IconCheckCircle from '~icons/ph/check-circle-duotone';
	import { errorMessage } from '$lib/api/client';
	import { completePasswordReset } from '$lib/api/password-reset';
	import AuthCard from '$lib/components/AuthCard.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import TextField from '$lib/components/ui/TextField.svelte';

	let token = $state('');
	let newPassword = $state('');
	let confirmPassword = $state('');
	let submitError = $state('');
	let isSubmitting = $state(false);
	let isDone = $state(false);

	onMount(() => {
		token = window.location.hash.slice(1);
		history.replaceState(null, '', window.location.pathname);
	});

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (newPassword !== confirmPassword) {
			submitError = 'Passwords do not match';
			return;
		}
		isSubmitting = true;
		submitError = '';
		try {
			await completePasswordReset(token, newPassword);
			isDone = true;
		} catch (error) {
			submitError = errorMessage(error);
		} finally {
			isSubmitting = false;
		}
	}
</script>

<PageHead title="Choose a new password" description="Finish resetting your password" />

{#if isDone}
	<AuthCard title="Password changed">
		<div class="flex flex-col items-center gap-3 text-center">
			<IconCheckCircle class="size-10 text-success" />
			<p class="text-ink-muted">Your password was changed and you were signed out on every device.</p>
			<a href="/login" class="inline-flex h-8 items-center rounded-md bg-accent px-3 font-medium text-accent-foreground hover:bg-accent-hover">
				Sign in
			</a>
		</div>
	</AuthCard>
{:else if !token}
	<AuthCard title="Link not valid">
		<p class="text-ink-muted">This page needs the link from your email. <a href="/forgot-password" class="text-accent hover:underline">Ask for a new link</a>.</p>
	</AuthCard>
{:else}
	<AuthCard title="Choose a new password">
		<form class="flex flex-col gap-3" onsubmit={handleSubmit}>
			<TextField label="New password" hint="At least 10 characters" type="password" autocomplete="new-password" required bind:value={newPassword} />
			<TextField label="Confirm new password" type="password" autocomplete="new-password" required bind:value={confirmPassword} />
			{#if submitError}
				<FormError message={submitError} />
			{/if}
			<Button type="submit" variant="primary" class="h-8" disabled={isSubmitting}>
				{isSubmitting ? 'Saving...' : 'Save new password'}
			</Button>
		</form>
	</AuthCard>
{/if}
