<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import type { RegisteredPasskey } from '$lib/api/passkeys';
	import { supportsPasskeys } from '$lib/passkeys/webauthn';
	import { session } from '$lib/stores/session.svelte';
	import { site } from '$lib/stores/site.svelte';
	import AuthCard from '$lib/components/AuthCard.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import AuthenticatorSetup from './AuthenticatorSetup.svelte';
	import PasskeySetup from './PasskeySetup.svelte';
	import RecoveryCodesList from './RecoveryCodesList.svelte';

	type Method = 'authenticator' | 'passkey';

	let recoveryCodes = $state<string[] | null>(null);
	let hasSavedCodes = $state(false);
	let method = $state<Method>('authenticator');
	let browserSupportsPasskeys = $state(false);

	const canUsePasskey = $derived(site.passkeysAvailable && browserSupportsPasskeys);

	onMount(() => {
		browserSupportsPasskeys = supportsPasskeys();
	});

	function handlePasskeyAdded(registered: RegisteredPasskey) {
		if (registered.recovery_codes) {
			recoveryCodes = registered.recovery_codes;
			return;
		}
		session.twoFactorEnabled();
	}

	async function handleSignOut() {
		await session.signOut();
		await goto('/login', { replaceState: true });
	}
</script>

{#if recoveryCodes}
	<AuthCard title="Save your recovery codes" description="Two-step sign-in is now on.">
		<RecoveryCodesList codes={recoveryCodes} />
		<label class="mt-4 flex items-center gap-2">
			<input type="checkbox" bind:checked={hasSavedCodes} class="accent-accent" />
			I have saved my recovery codes
		</label>
		<div class="mt-4">
			<Button variant="primary" class="h-8 w-full" disabled={!hasSavedCodes} onclick={() => session.twoFactorEnabled()}>Continue</Button>
		</div>
	</AuthCard>
{:else}
	<AuthCard
		title="Set up two-step sign-in"
		description={canUsePasskey
			? 'This server requires a second step when you sign in: a passkey or a code from an authenticator app.'
			: 'This server requires a code from an authenticator app when you sign in.'}
	>
		{#if canUsePasskey}
			<div class="mb-4 grid grid-cols-2 gap-1 rounded-md border border-line p-0.5" role="tablist">
				{#each [['authenticator', 'Authenticator app'], ['passkey', 'Passkey']] as [value, label] (value)}
					<button
						type="button"
						role="tab"
						aria-selected={method === value}
						class="h-7 rounded-sm text-[13px] font-medium {method === value ? 'bg-accent-soft text-accent' : 'text-ink-muted hover:bg-subtle'}"
						onclick={() => (method = value as Method)}
					>
						{label}
					</button>
				{/each}
			</div>
		{/if}
		{#if method === 'passkey' && canUsePasskey}
			<PasskeySetup onadded={handlePasskeyAdded} />
		{:else}
			<AuthenticatorSetup onenabled={(codes) => (recoveryCodes = codes)} />
		{/if}
		<div class="mt-4 text-center">
			<button type="button" class="text-xs text-ink-faint hover:text-ink hover:underline" onclick={handleSignOut}>
				Sign out instead
			</button>
		</div>
	</AuthCard>
{/if}
