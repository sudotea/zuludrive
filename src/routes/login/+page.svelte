<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import IconSignIn from '~icons/ph/sign-in';
	import { fetchSignInProviders, providerSignInUrl, type SignInProvider } from '$lib/api/oidc';
	import { site } from '$lib/stores/site.svelte';
	import { errorMessage } from '$lib/api/client';
	import { session } from '$lib/stores/session.svelte';
	import { supportsPasskeys } from '$lib/passkeys/webauthn';
	import AuthCard from '$lib/components/AuthCard.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
	import PasskeySignInButton from '$lib/components/sign-in/PasskeySignInButton.svelte';
	import SecondFactorStep from '$lib/components/sign-in/SecondFactorStep.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import TextField from '$lib/components/ui/TextField.svelte';

	let email = $state('');
	let password = $state('');
	let challengeToken = $state<string | null>(null);
	let submitError = $state('');
	let isSubmitting = $state(false);
	let providers = $state<SignInProvider[]>([]);
	let isAdminPasswordOpen = $state(false);
	let browserSupportsPasskeys = $state(false);

	const showPasswordForm = $derived(site.passwordLoginEnabled || providers.length === 0 || isAdminPasswordOpen);
	const showPasskeyButton = $derived(site.passkeysAvailable && browserSupportsPasskeys);

	const CHALLENGE_HASH_PREFIX = '#challenge=';

	onMount(async () => {
		browserSupportsPasskeys = supportsPasskeys();
		submitError = page.url.searchParams.get('error') ?? '';
		if (window.location.hash.startsWith(CHALLENGE_HASH_PREFIX)) {
			challengeToken = window.location.hash.slice(CHALLENGE_HASH_PREFIX.length);
			history.replaceState(null, '', window.location.pathname);
		}
		site.load();
		try {
			providers = await fetchSignInProviders();
		} catch {
			providers = [];
		}
	});

	async function finish() {
		await goto('/', { replaceState: true });
	}

	async function handlePassword(event: SubmitEvent) {
		event.preventDefault();
		submitError = '';
		isSubmitting = true;
		try {
			challengeToken = await session.signIn(email, password);
			if (!challengeToken) {
				await finish();
			}
		} catch (error) {
			submitError = errorMessage(error);
			password = '';
		} finally {
			isSubmitting = false;
		}
	}

	function startOver() {
		challengeToken = null;
		password = '';
		submitError = '';
	}
</script>

<PageHead title={challengeToken ? 'Two-step sign-in' : 'Sign in'} description={'Sign in to your drive'} />

{#if challengeToken}
	{#key challengeToken}
		<SecondFactorStep {challengeToken} onsignedin={finish} onstartover={startOver} />
	{/key}
{:else}
	<AuthCard title="Sign in">
		{#if site.signInMessage}
			<p class="mb-4 rounded-md bg-subtle px-3 py-2 text-[13px] whitespace-pre-line text-ink-muted">{site.signInMessage}</p>
		{/if}
		{#if !showPasswordForm}
			<div class="flex flex-col gap-1.5">
				{#if showPasskeyButton}
					<PasskeySignInButton onsignedin={finish} onerror={(message) => (submitError = message)} />
				{/if}
				{#each providers as provider (provider.id)}
					<a
						href={providerSignInUrl(provider.id)}
						class="inline-flex h-8 items-center justify-center gap-2 rounded-md border border-line-strong bg-surface px-3 text-[13px] font-medium hover:bg-subtle"
					>
						<IconSignIn class="size-4 text-ink-muted" />
						Sign in with {provider.display_name}
					</a>
				{/each}
			</div>
			{#if submitError}
				<div class="mt-3"><FormError message={submitError} /></div>
			{/if}
			<button
				type="button"
				class="mt-4 w-full text-center text-xs text-ink-faint hover:text-ink hover:underline"
				onclick={() => (isAdminPasswordOpen = true)}
			>
				Admin sign-in with password
			</button>
		{:else}
		<form class="flex flex-col gap-3" onsubmit={handlePassword}>
			<TextField label="Email" type="email" autocomplete="username" required bind:value={email} />
			<TextField
				label="Password"
				type="password"
				autocomplete="current-password"
				required
				bind:value={password}
			/>
			{#if site.passwordResetAvailable}
				<a href="/forgot-password" class="-mt-1 self-end text-xs text-accent hover:underline">Forgot password?</a>
			{/if}
			{#if submitError}
				<FormError message={submitError} />
			{/if}
			<Button type="submit" variant="primary" disabled={isSubmitting}>
				{isSubmitting ? 'Signing in...' : 'Sign in'}
			</Button>
		</form>
		{#if site.registrationOpen}
			<p class="mt-4 text-center text-xs text-ink-muted">
				New here? <a href="/signup" class="font-medium text-accent hover:underline">Create an account</a>
			</p>
		{/if}
		{#if (providers.length > 0 && site.passwordLoginEnabled) || showPasskeyButton}
			<div class="my-4 flex items-center gap-2 text-[11px] text-ink-faint uppercase">
				<span class="h-px flex-1 bg-line"></span>
				or
				<span class="h-px flex-1 bg-line"></span>
			</div>
			<div class="flex flex-col gap-1.5">
				{#if showPasskeyButton}
					<PasskeySignInButton onsignedin={finish} onerror={(message) => (submitError = message)} />
				{/if}
				{#each site.passwordLoginEnabled ? providers : [] as provider (provider.id)}
					<a
						href={providerSignInUrl(provider.id)}
						class="inline-flex h-8 items-center justify-center gap-2 rounded-md border border-line-strong bg-surface px-3 text-[13px] font-medium hover:bg-subtle"
					>
						<IconSignIn class="size-4 text-ink-muted" />
						Sign in with {provider.display_name}
					</a>
				{/each}
			</div>
		{/if}
		{#if !site.passwordLoginEnabled && providers.length > 0}
			<button
				type="button"
				class="mt-4 w-full text-center text-xs text-ink-faint hover:text-ink hover:underline"
				onclick={() => (isAdminPasswordOpen = false)}
			>
				Back to sign-in options
			</button>
		{/if}
		{/if}
	</AuthCard>
{/if}
