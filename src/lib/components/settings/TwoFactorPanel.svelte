<script lang="ts">
	import { onMount } from 'svelte';
	import IconShieldCheck from '~icons/ph/shield-check';
	import { errorMessage } from '$lib/api/client';
	import { disableTwoFactor, fetchTwoFactorStatus, regenerateRecoveryCodes, type TwoFactorStatus } from '$lib/api/two-factor';
	import { session } from '$lib/stores/session.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import AuthenticatorSetup from '$lib/components/two-factor/AuthenticatorSetup.svelte';
	import RecoveryCodesList from '$lib/components/two-factor/RecoveryCodesList.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import SettingsRow from '$lib/components/ui/SettingsRow.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import PasskeysPanel from './PasskeysPanel.svelte';

	type PasswordAction = 'disable' | 'regenerate';

	let status = $state<TwoFactorStatus | null>(null);
	let isSettingUp = $state(false);
	let newCodes = $state<string[] | null>(null);
	let pendingAction = $state<PasswordAction | null>(null);
	let password = $state('');
	let actionError = $state('');
	let isWorking = $state(false);

	const canTurnOffAuthenticator = $derived(!!status && (!status.required || status.passkey_count > 0));

	async function load() {
		try {
			status = await fetchTwoFactorStatus();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	onMount(load);

	function handleEnabled(codes: string[]) {
		isSettingUp = false;
		newCodes = codes;
		session.twoFactorEnabled();
		toasts.show('Authenticator app is on');
		load();
	}

	function handlePasskeyAdded(codes: string[] | null) {
		session.twoFactorEnabled();
		if (codes) {
			newCodes = codes;
		}
		load();
	}

	async function handlePasskeysChanged() {
		await load();
		if (status && !status.enabled) {
			session.twoFactorDisabled();
		}
	}

	function startAction(action: PasswordAction) {
		pendingAction = action;
		password = '';
		actionError = '';
	}

	async function handlePasswordAction(event: SubmitEvent) {
		event.preventDefault();
		isWorking = true;
		actionError = '';
		try {
			if (pendingAction === 'disable') {
				await disableTwoFactor(password);
				newCodes = null;
				toasts.show('Authenticator app is off');
			} else {
				newCodes = (await regenerateRecoveryCodes(password)).recovery_codes;
				toasts.show('New recovery codes created');
			}
			pendingAction = null;
			await load();
			if (status && !status.enabled) {
				session.twoFactorDisabled();
			}
		} catch (error) {
			actionError = errorMessage(error);
		} finally {
			isWorking = false;
		}
	}
</script>

<SettingsGroup title="Two-step sign-in" description="Ask for a code or a passkey after your password">
	{#if !status}
		<Skeleton class="m-2 h-8 rounded-md" />
	{:else if isSettingUp}
		<div class="px-2 py-2">
			<AuthenticatorSetup onenabled={handleEnabled} oncancel={() => (isSettingUp = false)} />
		</div>
	{:else}
		<SettingsRow
			label="Authenticator app"
			hint={status.authenticator_enabled
				? canTurnOffAuthenticator
					? 'On'
					: 'On. Required on this server, add a passkey to turn it off'
				: status.required && !status.enabled
					? 'Required on this server. Set this up or add a passkey'
					: 'Off'}
		>
			{#if status.authenticator_enabled}
				<div class="flex items-center gap-1.5">
					<IconShieldCheck class="size-4 text-success" />
					{#if canTurnOffAuthenticator}
						<Button onclick={() => startAction('disable')}>Turn off</Button>
					{/if}
				</div>
			{:else}
				<Button variant="primary" onclick={() => (isSettingUp = true)}>Set up</Button>
			{/if}
		</SettingsRow>

		{#if status.enabled}
			<SettingsRow
				label="Recovery codes"
				hint="{status.recovery_codes_remaining} of 10 left. Use one if you lose your phone or passkeys"
			>
				<Button onclick={() => startAction('regenerate')}>Create new codes</Button>
			</SettingsRow>
		{/if}

		{#if pendingAction}
			<form class="mx-2 mb-2 space-y-2 rounded-md border border-line bg-field p-2.5" onsubmit={handlePasswordAction}>
				<p class="text-xs text-ink-muted">
					{pendingAction === 'disable'
						? 'Enter your password to turn off the authenticator app.'
						: 'Enter your password. Your old recovery codes will stop working.'}
				</p>
				<input
					type="password"
					bind:value={password}
					required
					autocomplete="current-password"
					placeholder="Current password"
					class={INPUT_CLASS}
				/>
				{#if actionError}
					<FormError message={actionError} />
				{/if}
				<div class="flex justify-end gap-1.5">
					<Button onclick={() => (pendingAction = null)}>Cancel</Button>
					<Button type="submit" variant={pendingAction === 'disable' ? 'danger' : 'primary'} disabled={isWorking}>
						{pendingAction === 'disable' ? 'Turn off' : 'Create new codes'}
					</Button>
				</div>
			</form>
		{/if}

		{#if newCodes}
			<div class="mx-2 mb-2">
				<RecoveryCodesList codes={newCodes} />
				<div class="mt-2 flex justify-end">
					<Button onclick={() => (newCodes = null)}>Done</Button>
				</div>
			</div>
		{/if}
	{/if}
</SettingsGroup>

<PasskeysPanel onadded={handlePasskeyAdded} onchanged={handlePasskeysChanged} />
