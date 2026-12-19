<script lang="ts">
	import { onMount } from 'svelte';
	import IconFingerprint from '~icons/ph/fingerprint';
	import { errorMessage } from '$lib/api/client';
	import { fetchSecondFactorOptions, type SecondFactorOptions } from '$lib/api/passkeys';
	import { PasskeyCancelledError, supportsPasskeys } from '$lib/passkeys/webauthn';
	import { session } from '$lib/stores/session.svelte';
	import AuthCard from '$lib/components/AuthCard.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import TextField from '$lib/components/ui/TextField.svelte';

	type Method = 'passkey' | 'authenticator' | 'recovery';

	type Props = {
		challengeToken: string;
		onsignedin: () => void;
		onstartover: () => void;
	};

	let { challengeToken, onsignedin, onstartover }: Props = $props();

	const DESCRIPTIONS: Record<Method, string> = {
		passkey: 'Use your passkey to finish signing in.',
		authenticator: 'Enter the 6-digit code from your authenticator app.',
		recovery: 'Enter one of the recovery codes you saved.'
	};

	let options = $state<SecondFactorOptions | null>(null);
	let method = $state<Method>('authenticator');
	let code = $state('');
	let submitError = $state('');
	let isSubmitting = $state(false);

	const canUsePasskey = $derived(!!options?.passkey && supportsPasskeys());
	const otherMethods = $derived(
		([
			['passkey', 'Use a passkey', canUsePasskey],
			['authenticator', 'Use authenticator app', !!options?.authenticator],
			['recovery', 'Use a recovery code', true]
		] as [Method, string, boolean][]).filter(([value, , isAvailable]) => isAvailable && value !== method)
	);

	onMount(async () => {
		try {
			options = await fetchSecondFactorOptions(challengeToken);
			method = canUsePasskey ? 'passkey' : options.authenticator ? 'authenticator' : 'recovery';
		} catch (error) {
			options = { authenticator: true, passkey: false };
			submitError = errorMessage(error);
		}
	});

	function switchTo(next: Method) {
		method = next;
		code = '';
		submitError = '';
	}

	async function run(action: () => Promise<void>) {
		submitError = '';
		isSubmitting = true;
		try {
			await action();
			onsignedin();
		} catch (error) {
			if (!(error instanceof PasskeyCancelledError)) {
				submitError = errorMessage(error);
			}
			code = '';
		} finally {
			isSubmitting = false;
		}
	}

	function handleCode(event: SubmitEvent) {
		event.preventDefault();
		run(() => session.finishSignIn(challengeToken, code));
	}

	function handlePasskey() {
		run(() => session.finishSignInWithPasskey(challengeToken));
	}
</script>

<AuthCard title="Two-step sign-in" description={options ? DESCRIPTIONS[method] : undefined}>
	{#if !options}
		<Skeleton class="h-24 w-full rounded-md" />
	{:else}
		<div class="flex flex-col gap-3">
			{#if method === 'passkey'}
				{#if submitError}
					<FormError message={submitError} />
				{/if}
				<Button variant="primary" disabled={isSubmitting} onclick={handlePasskey}>
					<IconFingerprint class="size-4" />
					{isSubmitting ? 'Waiting for passkey...' : 'Use passkey'}
				</Button>
			{:else}
				<form class="flex flex-col gap-3" onsubmit={handleCode}>
					{#if method === 'recovery'}
						<TextField label="Recovery code" autocomplete="off" placeholder="abcde-fghjk" required bind:value={code} />
					{:else}
						<TextField
							label="Code"
							inputmode="numeric"
							autocomplete="one-time-code"
							placeholder="123456"
							required
							bind:value={code}
						/>
					{/if}
					{#if submitError}
						<FormError message={submitError} />
					{/if}
					<Button type="submit" variant="primary" disabled={isSubmitting}>
						{isSubmitting ? 'Checking...' : 'Continue'}
					</Button>
				</form>
			{/if}
			<div class="flex flex-wrap items-start justify-between gap-2 text-xs">
				<div class="flex flex-col items-start gap-1">
					{#each otherMethods as [value, label] (value)}
						<button type="button" class="text-accent hover:underline" onclick={() => switchTo(value)}>{label}</button>
					{/each}
				</div>
				<button type="button" class="text-ink-faint hover:text-ink hover:underline" onclick={onstartover}>Start over</button>
			</div>
		</div>
	{/if}
</AuthCard>
