<script lang="ts">
	import { goto } from '$app/navigation';
	import { errorMessage } from '$lib/api/client';
	import { createEncryptedFolder } from '$lib/api/encryption';
	import { folderHref } from '$lib/api/nodes';
	import { newFolderKey, wrapFolderKey } from '$lib/encryption/crypto';
	import { folderKeys } from '$lib/encryption/folder-keys.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import TextField from '$lib/components/ui/TextField.svelte';

	type Props = {
		open: boolean;
		parentId: string;
		onclose: () => void;
	};

	let { open, parentId, onclose }: Props = $props();

	const MIN_PASSWORD_CHARACTERS = 10;

	let name = $state('');
	let password = $state('');
	let confirmPassword = $state('');
	let understandsRisk = $state(false);
	let formError = $state('');
	let isCreating = $state(false);

	$effect(() => {
		if (open) {
			name = '';
			password = '';
			confirmPassword = '';
			understandsRisk = false;
			formError = '';
		}
	});

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (password.length < MIN_PASSWORD_CHARACTERS) {
			formError = `Use at least ${MIN_PASSWORD_CHARACTERS} characters`;
			return;
		}
		if (password !== confirmPassword) {
			formError = 'The passwords do not match';
			return;
		}
		isCreating = true;
		formError = '';
		try {
			const folderKey = await newFolderKey();
			const folder = await createEncryptedFolder(parentId, name.trim(), await wrapFolderKey(folderKey, password));
			folderKeys.remember(folder.id, folderKey);
			onclose();
			await goto(folderHref(folder.id));
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isCreating = false;
		}
	}
</script>

<Dialog {open} title="New encrypted folder" {onclose}>
	<form id="encrypted-folder-form" class="flex flex-col gap-3" onsubmit={handleSubmit}>
		<p class="text-[13px] text-ink-muted">
			Files and names in this folder are encrypted in your browser before they are uploaded. Nobody else, not even an admin, can read them.
			Encrypted folders cannot be shared, previewed on the server or searched.
		</p>
		<TextField label="Folder name" hint="The folder name itself is not encrypted" bind:value={name} required autocomplete="off" />
		<TextField
			label="Folder password"
			hint="At least {MIN_PASSWORD_CHARACTERS} characters"
			type="password"
			autocomplete="new-password"
			required
			bind:value={password}
		/>
		<TextField label="Confirm password" type="password" autocomplete="new-password" required bind:value={confirmPassword} />
		<label class="flex items-start gap-2 text-[13px]">
			<input type="checkbox" bind:checked={understandsRisk} class="mt-0.5 accent-accent" />
			<span>I understand that if I forget this password, the files in this folder are lost for good. It cannot be reset.</span>
		</label>
		{#if formError}
			<FormError message={formError} />
		{/if}
	</form>
	{#snippet footer()}
		<Button onclick={onclose}>Cancel</Button>
		<Button
			type="submit"
			form="encrypted-folder-form"
			variant="primary"
			disabled={isCreating || !understandsRisk || !name.trim() || !password}
		>
			{isCreating ? 'Creating...' : 'Create'}
		</Button>
	{/snippet}
</Dialog>
