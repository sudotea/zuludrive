<script lang="ts">
	import IconLock from '~icons/ph/lock-simple-duotone';
	import { errorMessage } from '$lib/api/client';
	import { removeLockPassword, setLockPassword, unlockNode } from '$lib/api/locks';
	import { notifyFolderChanged } from '$lib/stores/file-events';
	import { locks, type LockDialogMode } from '$lib/stores/locks.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	const TITLES: Record<LockDialogMode, string> = {
		unlock: 'Enter the password',
		set: 'Password protect',
		change: 'Change the password',
		remove: 'Remove the password'
	};

	const SUBMIT_LABELS: Record<LockDialogMode, string> = {
		unlock: 'Unlock',
		set: 'Protect',
		change: 'Change password',
		remove: 'Remove password'
	};

	let currentPassword = $state('');
	let newPassword = $state('');
	let repeatedPassword = $state('');
	let submitError = $state('');
	let isSubmitting = $state(false);

	const pending = $derived(locks.pending);
	const mode = $derived(pending?.mode ?? 'unlock');
	const asksCurrent = $derived(mode !== 'set');
	const asksNew = $derived(mode === 'set' || mode === 'change');
	const itemWord = $derived(pending?.node.kind === 'folder' ? 'folder' : 'file');

	$effect.pre(() => {
		if (pending) {
			currentPassword = '';
			newPassword = '';
			repeatedPassword = '';
			submitError = '';
		}
	});

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		if (!pending) return;
		if (asksNew && newPassword !== repeatedPassword) {
			submitError = 'The two passwords do not match';
			return;
		}
		isSubmitting = true;
		submitError = '';
		const nodeId = pending.node.id;
		try {
			if (mode === 'unlock') {
				await unlockNode(nodeId, currentPassword);
				locks.markUnlocked(nodeId);
			} else if (mode === 'remove') {
				await removeLockPassword(nodeId, currentPassword);
				locks.forget(nodeId);
				toasts.show('Password removed');
			} else {
				await setLockPassword(nodeId, newPassword, mode === 'change' ? currentPassword : null);
				locks.forget(nodeId);
				toasts.show(mode === 'set' ? `The ${itemWord} is now password protected` : 'Password changed');
			}
			if (mode !== 'unlock') notifyFolderChanged();
			locks.finish(true);
		} catch (error) {
			submitError = errorMessage(error);
		} finally {
			isSubmitting = false;
		}
	}
</script>

<Dialog open={pending !== null} title={TITLES[mode]} onclose={() => locks.finish(false)}>
	<form id="lock-dialog-form" class="flex flex-col gap-3" onsubmit={submit}>
		<div class="flex items-center gap-3 rounded-md bg-subtle px-3 py-2.5">
			<IconLock class="size-6 shrink-0 text-accent" />
			<div class="min-w-0">
				<p class="truncate font-medium" translate="no">{pending?.node.name ?? ''}</p>
				<p class="text-[12px] text-ink-faint">
					{#if mode === 'unlock'}
						This {itemWord} is password protected. It stays unlocked for an hour.
					{:else if mode === 'set'}
						Anyone who opens this {itemWord}, you included, must enter the password.
					{:else}
						Enter the current password to continue.
					{/if}
				</p>
			</div>
		</div>

		{#if asksCurrent}
			<input
				type="password"
				bind:value={currentPassword}
				placeholder={mode === 'unlock' ? 'Password' : 'Current password'}
				aria-label={mode === 'unlock' ? 'Password' : 'Current password'}
				autocomplete="current-password"
				class={INPUT_CLASS}
				required
			/>
		{/if}
		{#if asksNew}
			<input
				type="password"
				bind:value={newPassword}
				placeholder="New password"
				aria-label="New password"
				autocomplete="new-password"
				class={INPUT_CLASS}
				required
			/>
			<input
				type="password"
				bind:value={repeatedPassword}
				placeholder="Repeat the new password"
				aria-label="Repeat the new password"
				autocomplete="new-password"
				class={INPUT_CLASS}
				required
			/>
			<p class="text-[11px] text-ink-faint">Keep it somewhere safe. A forgotten password cannot be reset from ZuluDrive.</p>
		{/if}
		{#if submitError}
			<FormError message={submitError} />
		{/if}
	</form>

	{#snippet footer()}
		<Button onclick={() => locks.finish(false)} disabled={isSubmitting}>Cancel</Button>
		<Button type="submit" form="lock-dialog-form" variant={mode === 'remove' ? 'danger' : 'primary'} disabled={isSubmitting}>
			{SUBMIT_LABELS[mode]}
		</Button>
	{/snippet}
</Dialog>
