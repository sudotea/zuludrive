<script lang="ts">
	import { errorMessage } from '$lib/api/client';
	import { folderKeys } from '$lib/encryption/folder-keys.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import TextField from '$lib/components/ui/TextField.svelte';

	let { open, rootId, onclose }: { open: boolean; rootId: string; onclose: () => void } = $props();

	const MIN_PASSWORD_CHARACTERS = 10;

	let currentPassword = $state('');
	let newPassword = $state('');
	let confirmPassword = $state('');
	let formError = $state('');
	let isSaving = $state(false);

	$effect(() => {
		if (open) {
			currentPassword = '';
			newPassword = '';
			confirmPassword = '';
			formError = '';
		}
	});

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (newPassword.length < MIN_PASSWORD_CHARACTERS) {
			formError = `Use at least ${MIN_PASSWORD_CHARACTERS} characters`;
			return;
		}
		if (newPassword !== confirmPassword) {
			formError = 'The new passwords do not match';
			return;
		}
		isSaving = true;
		formError = '';
		try {
			const changed = await folderKeys.changePassword(rootId, currentPassword, newPassword);
			if (!changed) {
				formError = 'The current password is not right';
				return;
			}
			toasts.show('Folder password changed');
			onclose();
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isSaving = false;
		}
	}
</script>

<Dialog {open} title="Change folder password" {onclose}>
	<form id="folder-password-form" class="flex flex-col gap-3" onsubmit={handleSubmit}>
		<p class="text-[13px] text-ink-muted">Files stay as they are. Only the password that opens the folder changes.</p>
		<TextField label="Current password" type="password" autocomplete="current-password" required bind:value={currentPassword} />
		<TextField label="New password" type="password" autocomplete="new-password" required bind:value={newPassword} />
		<TextField label="Confirm new password" type="password" autocomplete="new-password" required bind:value={confirmPassword} />
		{#if formError}
			<FormError message={formError} />
		{/if}
	</form>
	{#snippet footer()}
		<Button onclick={onclose}>Cancel</Button>
		<Button type="submit" form="folder-password-form" variant="primary" disabled={isSaving}>
			{isSaving ? 'Saving...' : 'Change password'}
		</Button>
	{/snippet}
</Dialog>
