<script lang="ts">
	import { errorMessage } from '$lib/api/client';
	import {
		createAdminUser,
		setAdminUserPassword,
		updateAdminUser,
		type AdminUser
	} from '$lib/api/admin';
	import { bytesToGigabyteText, gigabyteTextToBytes } from '$lib/bytes';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		open: boolean;
		user: AdminUser | null;
		onsaved: () => void;
		onclose: () => void;
	};

	let { open, user, onsaved, onclose }: Props = $props();

	let displayName = $state('');
	let email = $state('');
	let password = $state('');
	let isAdmin = $state(false);
	let isDisabled = $state(false);
	let quotaText = $state('');
	let useDefaultQuota = $state(true);
	let formError = $state('');
	let isSaving = $state(false);

	const isEditing = $derived(user !== null);

	$effect.pre(() => {
		if (!open) {
			return;
		}
		displayName = user?.display_name ?? '';
		email = user?.email ?? '';
		password = '';
		isAdmin = user?.is_admin ?? false;
		isDisabled = user?.is_disabled ?? false;
		quotaText = bytesToGigabyteText(user?.quota_bytes ?? null);
		useDefaultQuota = user === null;
		formError = '';
	});

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		const quotaBytes = gigabyteTextToBytes(quotaText);
		if (quotaBytes === undefined) {
			formError = 'Quota must be a number of gigabytes, or empty for no limit';
			return;
		}

		isSaving = true;
		formError = '';
		try {
			if (user) {
				await updateAdminUser(user.id, {
					display_name: displayName,
					email,
					is_admin: isAdmin,
					is_disabled: isDisabled,
					quota_bytes: quotaBytes
				});
				if (password) {
					await setAdminUserPassword(user.id, password);
				}
			} else {
				await createAdminUser({
					email,
					display_name: displayName,
					password,
					is_admin: isAdmin,
					...(useDefaultQuota ? {} : { quota_bytes: quotaBytes })
				});
			}
			onsaved();
			onclose();
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isSaving = false;
		}
	}
</script>

<Dialog {open} title={isEditing ? 'Edit user' : 'New user'} {onclose}>
	<form id="user-form" class="space-y-2.5" onsubmit={handleSubmit}>
		<div class="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
			<FormField label="Display name">
				<input bind:value={displayName} class={INPUT_CLASS} autocomplete="off" />
			</FormField>
			<FormField label="Email">
				<input type="email" required bind:value={email} class={INPUT_CLASS} autocomplete="off" />
			</FormField>
		</div>

		<FormField
			label={isEditing ? 'New password' : 'Password'}
			hint={isEditing ? 'Leave empty to keep the current password. Setting one signs the user out.' : 'At least 10 characters'}
		>
			<input
				type="password"
				required={!isEditing}
				bind:value={password}
				class={INPUT_CLASS}
				autocomplete="new-password"
			/>
		</FormField>

		<FormField label="Storage quota (GB)" hint="Empty means no limit">
			{#if !isEditing}
				<label class="mb-1 flex items-center gap-2 text-xs text-ink-muted">
					<input type="checkbox" bind:checked={useDefaultQuota} class="accent-accent" />
					Use the server default quota
				</label>
			{/if}
			<input
				inputmode="decimal"
				placeholder="No limit"
				bind:value={quotaText}
				disabled={!isEditing && useDefaultQuota}
				class={INPUT_CLASS}
			/>
		</FormField>

		<div class="flex flex-wrap gap-x-4 gap-y-1.5 pt-1">
			<label class="flex items-center gap-2">
				<input type="checkbox" bind:checked={isAdmin} class="accent-accent" />
				Administrator
			</label>
			{#if isEditing}
				<label class="flex items-center gap-2">
					<input type="checkbox" bind:checked={isDisabled} class="accent-accent" />
					Disabled (cannot sign in, links stop working)
				</label>
			{/if}
		</div>

		{#if formError}
			<FormError message={formError} />
		{/if}
	</form>

	{#snippet footer()}
		<Button onclick={onclose} disabled={isSaving}>Cancel</Button>
		<Button type="submit" form="user-form" variant="primary" disabled={isSaving}>
			{isEditing ? 'Save' : 'Create user'}
		</Button>
	{/snippet}
</Dialog>
