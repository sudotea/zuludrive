<script lang="ts">
	import { onMount } from 'svelte';
	import IconPlus from '~icons/ph/plus';
	import { errorMessage } from '$lib/api/client';
	import { fetchPasskeys, type PasskeyList, type RegisteredPasskey } from '$lib/api/passkeys';
	import { supportsPasskeys } from '$lib/passkeys/webauthn';
	import { session } from '$lib/stores/session.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import PasskeySetup from '$lib/components/two-factor/PasskeySetup.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import SettingsRow from '$lib/components/ui/SettingsRow.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import PasskeyRow from './PasskeyRow.svelte';

	type Props = {
		onadded: (recoveryCodes: string[] | null) => void;
		onchanged: () => void;
	};

	let { onadded, onchanged }: Props = $props();

	let list = $state<PasskeyList | null>(null);
	let browserSupportsPasskeys = $state(true);
	let isAdding = $state(false);

	const needsPassword = $derived(session.user?.has_password ?? true);

	async function load() {
		try {
			list = await fetchPasskeys();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	onMount(() => {
		browserSupportsPasskeys = supportsPasskeys();
		load();
	});

	async function handleAdded(registered: RegisteredPasskey) {
		isAdding = false;
		toasts.show('Passkey added');
		await load();
		onadded(registered.recovery_codes);
	}

	async function handleChanged() {
		await load();
		onchanged();
	}
</script>

<SettingsGroup
	title="Passkeys"
	description="Sign in with your fingerprint, face, screen lock or a security key. A passkey also works as the second step after your password."
>
	{#if !list}
		<Skeleton class="m-2 h-8 rounded-md" />
	{:else if !list.available}
		<SettingsRow label="Not available" hint="Passkeys need the server's public address to be set. Ask your admin.">
			<span></span>
		</SettingsRow>
	{:else if !browserSupportsPasskeys}
		<SettingsRow label="Not supported" hint="This browser cannot use passkeys">
			<span></span>
		</SettingsRow>
	{:else}
		{#if list.passkeys.length > 0}
			<ul class="space-y-1 px-1 pt-1">
				{#each list.passkeys as passkey (passkey.id)}
					<PasskeyRow {passkey} {needsPassword} onchanged={handleChanged} />
				{/each}
			</ul>
		{/if}

		{#if isAdding}
			<div class="mx-2 my-2 rounded-md border border-line bg-field p-2.5">
				<PasskeySetup onadded={handleAdded} oncancel={() => (isAdding = false)} />
			</div>
		{:else}
			<SettingsRow
				label={list.passkeys.length === 0 ? 'No passkeys yet' : `${list.passkeys.length} passkey(s)`}
				hint="Your device or password manager will ask you to confirm"
			>
				<Button variant={list.passkeys.length === 0 ? 'primary' : 'secondary'} onclick={() => (isAdding = true)}>
					<IconPlus class="size-4" />
					Add passkey
				</Button>
			</SettingsRow>
		{/if}
	{/if}
</SettingsGroup>
