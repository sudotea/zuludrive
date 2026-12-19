<script lang="ts">
	import { onMount } from 'svelte';
	import IconCopy from '~icons/ph/copy';
	import IconKey from '~icons/ph/key';
	import IconPassword from '~icons/ph/password';
	import IconTrash from '~icons/ph/trash';
	import { errorMessage } from '$lib/api/client';
	import {
		addSshKey,
		createAppPassword,
		fetchSftpAccess,
		removeSshKey,
		revokeAppPassword,
		type SftpAccess
	} from '$lib/api/sftp';
	import { formatDateTime } from '$lib/format';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import { site } from '$lib/stores/site.svelte';
	import WebDavDetails from './WebDavDetails.svelte';

	let access = $state<SftpAccess | null>(null);
	let keyName = $state('');
	let publicKey = $state('');
	let keyError = $state('');
	let appPasswordName = $state('');
	let newAppPassword = $state<string | null>(null);

	async function load() {
		try {
			access = await fetchSftpAccess();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	onMount(load);

	const connectCommand = $derived(access ? `sftp -P ${access.port} ${access.username}@${access.host}` : '');

	async function copy(text: string, label: string) {
		await navigator.clipboard.writeText(text);
		toasts.show(`${label} copied`);
	}

	async function handleAddKey(event: SubmitEvent) {
		event.preventDefault();
		keyError = '';
		try {
			await addSshKey(keyName, publicKey);
			keyName = '';
			publicKey = '';
			toasts.show('SSH key added');
			await load();
		} catch (error) {
			keyError = errorMessage(error);
		}
	}

	async function handleRemoveKey(keyId: string, name: string) {
		const confirmed = await confirmations.ask({
			title: 'Remove SSH key',
			message: `Devices using "${name}" will no longer be able to connect.`,
			confirmLabel: 'Remove',
			danger: true
		});
		if (!confirmed) return;
		try {
			await removeSshKey(keyId);
			await load();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	async function handleCreatePassword(event: SubmitEvent) {
		event.preventDefault();
		try {
			newAppPassword = (await createAppPassword(appPasswordName)).password;
			appPasswordName = '';
			await load();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	async function handleRevokePassword(passwordId: string, name: string) {
		const confirmed = await confirmations.ask({
			title: 'Revoke app password',
			message: `Apps using "${name}" will be signed out and cannot connect again.`,
			confirmLabel: 'Revoke',
			danger: true
		});
		if (!confirmed) return;
		try {
			await revokeAppPassword(passwordId);
			await load();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}
</script>

{#if access}
	<SettingsGroup
		title={site.webdavEnabled ? 'SFTP and WebDAV access' : 'SFTP access'}
		description="Open your drive from FileZilla, WinSCP, Cyberduck, Finder, Windows Explorer or your file manager"
	>
		{#if !access.is_enabled && !site.webdavEnabled}
			<p class="px-2 py-2 text-xs text-ink-faint">An admin has not turned on SFTP or WebDAV on this server.</p>
		{:else}
			<div class="space-y-4 px-2 py-2">
				{#if site.webdavEnabled}
					<WebDavDetails username={access.username} oncopy={copy} />
				{/if}
				{#if access.is_enabled}
				<dl class="grid grid-cols-1 gap-x-6 gap-y-2 rounded-md bg-field p-3 sm:grid-cols-3">
					<div>
						<dt class="text-[11px] text-ink-faint">Host</dt>
						<dd class="truncate font-mono text-[12px]">{access.host}</dd>
					</div>
					<div>
						<dt class="text-[11px] text-ink-faint">Port</dt>
						<dd class="font-mono text-[12px]">{access.port}</dd>
					</div>
					<div>
						<dt class="text-[11px] text-ink-faint">Username</dt>
						<dd class="truncate font-mono text-[12px]">{access.username}</dd>
					</div>
					<div class="sm:col-span-3">
						<dt class="text-[11px] text-ink-faint">Command</dt>
						<dd class="flex items-center gap-2">
							<code class="min-w-0 flex-1 truncate font-mono text-[12px]">{connectCommand}</code>
							<button type="button" class="rounded-sm p-1 text-ink-faint hover:bg-subtle hover:text-ink" aria-label="Copy command" onclick={() => copy(connectCommand, 'Command')}>
								<IconCopy class="size-4" />
							</button>
						</dd>
					</div>
					{#if access.host_fingerprint}
						<div class="sm:col-span-3">
							<dt class="text-[11px] text-ink-faint">Server fingerprint (check it the first time you connect)</dt>
							<dd class="truncate font-mono text-[11px]">{access.host_fingerprint}</dd>
						</div>
					{/if}
				</dl>
				<p class="text-xs text-ink-faint">
					Sign in with an SSH key, an app password, or {access.allows_account_password
						? 'your account password.'
						: 'an app password (your account password does not work here because of two-step sign-in or server settings).'}
					Deleting a file over SFTP moves it to the trash.
				</p>

				<section aria-label="SSH keys">
					<h3 class="mb-1.5 flex items-center gap-1.5 text-xs font-semibold"><IconKey class="size-4 text-ink-faint" /> SSH keys</h3>
					{#if access.keys.length > 0}
						<ul class="mb-2 space-y-0.5">
							{#each access.keys as key (key.id)}
								<li class="flex items-center gap-2 rounded-md px-2 py-1.5 hover:bg-subtle/60">
									<div class="min-w-0 flex-1">
										<p class="truncate font-medium">{key.name}</p>
										<p class="truncate font-mono text-[10px] text-ink-faint">
											{key.fingerprint}, {key.last_used_at ? `used ${formatDateTime(key.last_used_at)}` : 'never used'}
										</p>
									</div>
									<button type="button" class="rounded-md p-1.5 text-ink-faint hover:bg-danger-soft hover:text-danger" aria-label="Remove {key.name}" onclick={() => handleRemoveKey(key.id, key.name)}>
										<IconTrash class="size-4" />
									</button>
								</li>
							{/each}
						</ul>
					{/if}
					<form class="space-y-2" onsubmit={handleAddKey}>
						<input bind:value={keyName} maxlength="60" placeholder="Name, for example Laptop" aria-label="Key name" class={INPUT_CLASS} />
						<textarea
							bind:value={publicKey}
							rows="2"
							required
							placeholder="ssh-ed25519 AAAA... you@laptop"
							aria-label="Public key"
							class="{INPUT_CLASS} h-auto py-1.5 font-mono text-[11px]"
						></textarea>
						{#if keyError}
							<FormError message={keyError} />
						{/if}
						<Button type="submit" disabled={!publicKey.trim()}>Add key</Button>
					</form>
				</section>
				{/if}

				<section aria-label="App passwords">
					<h3 class="mb-1.5 flex items-center gap-1.5 text-xs font-semibold"><IconPassword class="size-4 text-ink-faint" /> App passwords</h3>
					{#if newAppPassword}
						<div class="mb-2 flex items-center gap-2 rounded-md bg-accent-soft p-2.5">
							<code class="min-w-0 flex-1 font-mono text-[14px] break-all select-all">{newAppPassword}</code>
							<Button onclick={() => newAppPassword && copy(newAppPassword, 'App password')}>
								<IconCopy class="size-4" />
								Copy
							</Button>
						</div>
						<p class="mb-2 text-[11px] text-ink-faint">Shown only now. Use it as the password in your SFTP or WebDAV app.</p>
					{/if}
					{#if access.app_passwords.length > 0}
						<ul class="mb-2 space-y-0.5">
							{#each access.app_passwords as appPassword (appPassword.id)}
								<li class="flex items-center gap-2 rounded-md px-2 py-1.5 hover:bg-subtle/60">
									<div class="min-w-0 flex-1">
										<p class="truncate font-medium">{appPassword.name}</p>
										<p class="truncate font-mono text-[10px] text-ink-faint">
											created {formatDateTime(appPassword.created_at)}, {appPassword.last_used_at
												? `used ${formatDateTime(appPassword.last_used_at)}`
												: 'never used'}
										</p>
									</div>
									<button type="button" class="rounded-md p-1.5 text-ink-faint hover:bg-danger-soft hover:text-danger" aria-label="Revoke {appPassword.name}" onclick={() => handleRevokePassword(appPassword.id, appPassword.name)}>
										<IconTrash class="size-4" />
									</button>
								</li>
							{/each}
						</ul>
					{/if}
					<form class="flex gap-2" onsubmit={handleCreatePassword}>
						<input bind:value={appPasswordName} maxlength="60" placeholder="Name, for example FileZilla" aria-label="App password name" class={INPUT_CLASS} />
						<Button type="submit">Create</Button>
					</form>
				</section>
			</div>
		{/if}
	</SettingsGroup>
{/if}
