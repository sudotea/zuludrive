<script lang="ts">
	import IconShieldLock from '~icons/ph/shield-check-duotone';
	import { errorMessage } from '$lib/api/client';
	import { folderKeys } from '$lib/encryption/folder-keys.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import TextField from '$lib/components/ui/TextField.svelte';

	let { rootId, folderName }: { rootId: string; folderName: string } = $props();

	let password = $state('');
	let formError = $state('');
	let isUnlocking = $state(false);

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		isUnlocking = true;
		formError = '';
		try {
			const unlocked = await folderKeys.unlock(rootId, password);
			if (!unlocked) formError = 'That password is not right';
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isUnlocking = false;
		}
	}
</script>

<div class="flex h-full items-center justify-center p-4">
	<form class="flex w-full max-w-sm flex-col gap-3 rounded-md border border-line bg-surface p-5" onsubmit={handleSubmit}>
		<div class="flex items-center gap-2">
			<IconShieldLock class="size-6 text-accent" />
			<h2 class="text-[15px] font-semibold">{folderName} is encrypted</h2>
		</div>
		<p class="text-[13px] text-ink-muted">
			Enter the folder password. Files are decrypted in this browser only, and the folder locks again when you close or reload the page.
		</p>
		<TextField label="Folder password" type="password" autocomplete="current-password" required bind:value={password} />
		{#if formError}
			<FormError message={formError} />
		{/if}
		<Button type="submit" variant="primary" class="h-8" disabled={isUnlocking || !password}>
			{isUnlocking ? 'Unlocking...' : 'Unlock'}
		</Button>
	</form>
</div>
