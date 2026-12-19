<script lang="ts">
	import { onMount } from 'svelte';
	import IconDesktop from '~icons/ph/desktop';
	import IconDeviceMobile from '~icons/ph/device-mobile';
	import IconX from '~icons/ph/x';
	import { errorMessage } from '$lib/api/client';
	import { changePassword, endOtherSessions, endSession, fetchSessions, type SessionInfo } from '$lib/api/me';
	import { formatDateTime } from '$lib/format';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import { session } from '$lib/stores/session.svelte';
	import LinkedAccountsPanel from './LinkedAccountsPanel.svelte';
	import SftpPanel from './SftpPanel.svelte';
	import TwoFactorPanel from './TwoFactorPanel.svelte';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import SettingsRow from '$lib/components/ui/SettingsRow.svelte';

	const MOBILE_PATTERN = /android|iphone|ipad|mobile/i;
	const BROWSERS: [RegExp, string][] = [
		[/edg\//i, 'Edge'],
		[/firefox\//i, 'Firefox'],
		[/chrome\//i, 'Chrome'],
		[/safari\//i, 'Safari'],
		[/curl\//i, 'curl']
	];
	const SYSTEMS: [RegExp, string][] = [
		[/windows/i, 'Windows'],
		[/android/i, 'Android'],
		[/iphone|ipad/i, 'iOS'],
		[/mac os/i, 'macOS'],
		[/linux/i, 'Linux']
	];

	let currentPassword = $state('');
	let newPassword = $state('');
	let confirmPassword = $state('');
	let passwordError = $state('');
	let isChanging = $state(false);
	let sessions = $state<SessionInfo[]>([]);
	let isLoadingSessions = $state(true);

	const hasPassword = $derived(session.user?.has_password ?? true);

	async function loadSessions() {
		try {
			sessions = await fetchSessions();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isLoadingSessions = false;
		}
	}

	onMount(loadSessions);

	function describeDevice(userAgent: string | null): string {
		if (!userAgent) return 'Unknown device';
		const browser = BROWSERS.find(([pattern]) => pattern.test(userAgent))?.[1] ?? 'Browser';
		const system = SYSTEMS.find(([pattern]) => pattern.test(userAgent))?.[1];
		return system ? `${browser} on ${system}` : browser;
	}

	async function handlePasswordChange(event: SubmitEvent) {
		event.preventDefault();
		if (newPassword !== confirmPassword) {
			passwordError = 'New passwords do not match';
			return;
		}
		isChanging = true;
		passwordError = '';
		try {
			const result = await changePassword(currentPassword, newPassword);
			currentPassword = newPassword = confirmPassword = '';
			toasts.show(result.ended > 0 ? `Password changed, ${result.ended} other device(s) signed out` : 'Password changed');
			if (session.user && !session.user.has_password) {
				session.updateProfile({ ...session.user, has_password: true });
			}
			await loadSessions();
		} catch (error) {
			passwordError = errorMessage(error);
		} finally {
			isChanging = false;
		}
	}

	async function handleEnd(sessionInfo: SessionInfo) {
		try {
			await endSession(sessionInfo.id);
			sessions = sessions.filter((existing) => existing.id !== sessionInfo.id);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	async function handleEndOthers() {
		try {
			const result = await endOtherSessions();
			toasts.show(`Signed out ${result.ended} other device(s)`);
			await loadSessions();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}
</script>

<SettingsGroup
	title={hasPassword ? 'Password' : 'Set a password'}
	description={hasPassword ? 'Changing it signs out your other devices' : 'You sign in with a linked account. A password lets you sign in without it.'}
>
	<form class="max-w-md space-y-2.5 px-2 py-2" onsubmit={handlePasswordChange}>
		{#if hasPassword}
			<FormField label="Current password">
				<input type="password" bind:value={currentPassword} required class={INPUT_CLASS} autocomplete="current-password" />
			</FormField>
		{/if}
		<FormField label="New password" hint="At least 10 characters">
			<input type="password" bind:value={newPassword} required class={INPUT_CLASS} autocomplete="new-password" />
		</FormField>
		<FormField label="Confirm new password">
			<input type="password" bind:value={confirmPassword} required class={INPUT_CLASS} autocomplete="new-password" />
		</FormField>
		{#if passwordError}
			<FormError message={passwordError} />
		{/if}
		<Button type="submit" variant="primary" disabled={isChanging}>{isChanging ? 'Saving...' : hasPassword ? 'Change password' : 'Set password'}</Button>
	</form>
</SettingsGroup>

<TwoFactorPanel />

<LinkedAccountsPanel />

<SftpPanel />

<SettingsGroup title="Signed-in devices" description="Where your account is signed in right now">
	{#if sessions.length > 1}
		<SettingsRow label="Other devices" hint="Sign out everywhere except this device">
			<Button onclick={handleEndOthers}>Sign out other devices</Button>
		</SettingsRow>
	{/if}
	{#if isLoadingSessions}
		<Skeleton class="h-10 w-full rounded-md" />
	{:else}
		<ul class="space-y-1 px-1 pb-1">
			{#each sessions as sessionInfo (sessionInfo.id)}
				{@const isMobile = MOBILE_PATTERN.test(sessionInfo.user_agent ?? '')}
				<li class="flex items-center gap-2.5 rounded-sm px-2 py-1.5 hover:bg-subtle">
					{#if isMobile}
						<IconDeviceMobile class="size-5 shrink-0 text-ink-muted" />
					{:else}
						<IconDesktop class="size-5 shrink-0 text-ink-muted" />
					{/if}
					<div class="min-w-0 flex-1">
						<p class="flex items-center gap-1.5 truncate">
							{describeDevice(sessionInfo.user_agent)}
							{#if sessionInfo.is_current}
								<span class="rounded-sm bg-accent-soft px-1 font-mono text-[10px] text-accent uppercase">this device</span>
							{/if}
						</p>
						<p class="truncate font-mono text-[10px] text-ink-faint">
							{sessionInfo.client_ip ?? 'unknown address'}, active {formatDateTime(sessionInfo.last_seen_at)}
						</p>
					</div>
					{#if !sessionInfo.is_current}
						<button
							type="button"
							class="rounded-sm p-1 text-ink-faint hover:bg-danger-soft hover:text-danger"
							aria-label="Sign out this device"
							title="Sign out"
							onclick={() => handleEnd(sessionInfo)}
						>
							<IconX class="size-4" />
						</button>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
</SettingsGroup>
