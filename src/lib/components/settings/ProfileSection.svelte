<script lang="ts">
	import IconCamera from '~icons/ph/camera';
	import IconDownload from '~icons/ph/download-simple';
	import IconTrash from '~icons/ph/trash';
	import { errorMessage } from '$lib/api/client';
	import { removeAvatar, updateProfile, uploadAvatar } from '$lib/api/me';
	import { session } from '$lib/stores/session.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import UserAvatar from '$lib/components/UserAvatar.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import SettingsRow from '$lib/components/ui/SettingsRow.svelte';

	const user = $derived(session.user);

	let displayName = $state(session.user?.display_name ?? '');
	let email = $state(session.user?.email ?? '');
	let currentPassword = $state('');
	let formError = $state('');
	let isSaving = $state(false);
	let isUploading = $state(false);
	let photoInput: HTMLInputElement | undefined = $state();

	const emailChanged = $derived(user !== null && user.has_password && email.trim().toLowerCase() !== user.email);

	async function handleSave(event: SubmitEvent) {
		event.preventDefault();
		isSaving = true;
		formError = '';
		try {
			const saved = await updateProfile({
				display_name: displayName,
				email,
				current_password: emailChanged ? currentPassword : undefined
			});
			session.updateProfile(saved);
			currentPassword = '';
			toasts.show('Profile saved');
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isSaving = false;
		}
	}

	async function handlePhoto(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = '';
		if (!file) {
			return;
		}
		isUploading = true;
		try {
			session.updateProfile(await uploadAvatar(file));
			toasts.show('Profile photo updated');
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isUploading = false;
		}
	}

	async function handleRemovePhoto() {
		if (!user) {
			return;
		}
		try {
			await removeAvatar();
			session.updateProfile({ ...user, avatar_url: null });
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}
</script>

{#if user}
	<SettingsGroup title="Photo" description="PNG, JPEG, GIF or WebP, up to 10 MB. Resized to 512 pixels and photo details such as location are removed.">
		<div class="flex flex-wrap items-center gap-3 px-2 py-2">
		<UserAvatar name={user.display_name || user.email} avatarUrl={user.avatar_url} size="large" />
		<div class="flex flex-wrap gap-1.5">
			<Button onclick={() => photoInput?.click()} disabled={isUploading}>
				<IconCamera class="size-4" />
				{isUploading ? 'Uploading...' : 'Change photo'}
			</Button>
			{#if user.avatar_url}
				<Button variant="ghost" onclick={handleRemovePhoto}>
					<IconTrash class="size-4" />
					Remove
				</Button>
			{/if}
		</div>
		<input bind:this={photoInput} type="file" accept="image/png,image/jpeg,image/gif,image/webp" class="hidden" onchange={handlePhoto} />
		</div>
	</SettingsGroup>

	<SettingsGroup title="Details" description="Shown to people you share with">
	<form class="space-y-2.5 px-2 py-2" onsubmit={handleSave}>
		<div class="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
			<FormField label="Display name">
				<input bind:value={displayName} required class={INPUT_CLASS} autocomplete="name" />
			</FormField>
			<FormField label="Email">
				<input type="email" bind:value={email} required class={INPUT_CLASS} autocomplete="email" />
			</FormField>
		</div>
		{#if emailChanged}
			<FormField label="Current password" hint="Needed to change your email">
				<input type="password" bind:value={currentPassword} required class={INPUT_CLASS} autocomplete="current-password" />
			</FormField>
		{/if}
		{#if formError}
			<FormError message={formError} />
		{/if}
		<div class="flex justify-end">
			<Button type="submit" variant="primary" disabled={isSaving}>{isSaving ? 'Saving...' : 'Save profile'}</Button>
		</div>
	</form>
	</SettingsGroup>
{/if}

<SettingsGroup title="Your data" description="A copy of the personal data kept about your account">
	<SettingsRow
		label="Download your data"
		hint="Your profile, sign-in methods, sessions, groups, sharing, comments, activity and settings as JSON files in one zip. Your files are downloaded separately under Storage."
	>
		<a
			href="/api/v1/me/data-export"
			download
			class="inline-flex h-7 items-center gap-1.5 rounded-md border border-line bg-surface px-2.5 text-[13px] font-medium hover:bg-subtle"
		>
			<IconDownload class="size-4" />
			Download zip
		</a>
	</SettingsRow>
</SettingsGroup>
