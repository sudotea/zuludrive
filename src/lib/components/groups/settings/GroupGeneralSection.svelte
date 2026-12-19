<script lang="ts">
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import IconSignOut from '~icons/ph/sign-out';
	import IconTrash from '~icons/ph/trash';
	import { errorMessage } from '$lib/api/client';
	import { deleteGroup, removeGroupMember, updateGroup, type Group } from '$lib/api/people';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { session } from '$lib/stores/session.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import ColorPicker from '$lib/components/ColorPicker.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import SettingsRow from '$lib/components/ui/SettingsRow.svelte';
	import { GROUP_ICONS } from '$lib/groups/appearance';
	import GroupBadge from '../GroupBadge.svelte';

	let { group, onchanged }: { group: Group; onchanged: () => void } = $props();

	let name = $state('');
	let description = $state('');
	let iconKey = $state('users-three');
	let color = $state('indigo');
	let formError = $state('');
	let isSaving = $state(false);

	const isManager = $derived(group.role === 'manager');
	const hasChanges = $derived(
		name.trim() !== group.name || description.trim() !== group.description || iconKey !== group.icon || color !== group.color
	);

	$effect(() => {
		const current = group;
		untrack(() => {
			name = current.name;
			description = current.description;
			iconKey = current.icon;
			color = current.color;
		});
	});

	async function handleSave(event: SubmitEvent) {
		event.preventDefault();
		if (!hasChanges) return;
		isSaving = true;
		formError = '';
		try {
			await updateGroup(group.id, { name, description, icon: iconKey, color });
			toasts.show('Group saved');
			onchanged();
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isSaving = false;
		}
	}

	async function leaveGroup() {
		const userId = session.user?.id;
		if (!userId) return;
		const confirmed = await confirmations.ask({
			title: `Leave ${group.name}?`,
			message: 'You lose access to the group folder until a manager adds you again.',
			confirmLabel: 'Leave group',
			danger: true
		});
		if (!confirmed) return;
		try {
			await removeGroupMember(group.id, userId);
			toasts.show('You left the group');
			await goto('/groups');
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	async function removeGroup() {
		const confirmed = await confirmations.ask({
			title: `Delete ${group.name}?`,
			message: 'The group and its members list are removed. The group folder must be empty first.',
			confirmLabel: 'Delete group',
			danger: true
		});
		if (!confirmed) return;
		try {
			await deleteGroup(group.id);
			toasts.show('Group deleted');
			await goto('/groups');
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}
</script>

<SettingsGroup title="Group" description={isManager ? 'Shown to every member' : 'Only managers can change these'}>
	<form class="space-y-3 px-2 py-2" onsubmit={handleSave}>
		<div class="flex items-center gap-3">
			<GroupBadge icon={iconKey} color={color} size="large" />
			<div class="min-w-0">
				<p class="truncate text-[15px] font-semibold">{name || group.name}</p>
				<p class="text-xs text-ink-faint">
					{group.member_count} {group.member_count === 1 ? 'member' : 'members'}, you are a {group.role}
				</p>
			</div>
		</div>
		<FormField label="Name">
			<input bind:value={name} maxlength="80" disabled={!isManager} class={INPUT_CLASS} />
		</FormField>
		<FormField label="Description">
			<textarea
				bind:value={description}
				maxlength="300"
				rows="2"
				disabled={!isManager}
				placeholder="What this group is for"
				class="{INPUT_CLASS} h-auto py-1.5"
			></textarea>
		</FormField>
		{#if isManager}
			<div>
				<p class="mb-1.5 text-xs font-medium text-ink-muted">Icon</p>
				<div class="grid grid-cols-8 gap-1.5 sm:grid-cols-12" role="radiogroup" aria-label="Icon">
					{#each Object.entries(GROUP_ICONS) as [key, Icon] (key)}
						{@const isActive = iconKey === key}
						<button
							type="button"
							role="radio"
							aria-checked={isActive}
							aria-label={key.replaceAll('-', ' ')}
							title={key.replaceAll('-', ' ')}
							class="flex aspect-square items-center justify-center rounded-md border {isActive
								? 'border-accent bg-accent-soft text-accent'
								: 'border-line bg-surface text-ink-muted hover:bg-subtle hover:text-ink'}"
							onclick={() => (iconKey = key)}
						>
							<Icon class="size-4" />
						</button>
					{/each}
				</div>
			</div>
			<div>
				<p class="mb-1.5 text-xs font-medium text-ink-muted">Color</p>
				<ColorPicker value={color} onchange={(picked) => (color = picked ?? 'indigo')} />
			</div>
			{#if formError}
				<FormError message={formError} />
			{/if}
			<div class="flex justify-end">
				<Button type="submit" variant="primary" disabled={!hasChanges || isSaving}>
					{isSaving ? 'Saving...' : 'Save changes'}
				</Button>
			</div>
		{/if}
	</form>
</SettingsGroup>

<SettingsGroup title="Membership">
	<SettingsRow label="Leave this group" hint="You can be added again by a manager">
		<Button onclick={leaveGroup}>
			<IconSignOut class="size-4" />
			Leave group
		</Button>
	</SettingsRow>
	{#if isManager}
		<SettingsRow label="Delete this group" hint="Removes the group for everyone. The group folder must be empty">
			<Button variant="ghost" class="hover:bg-danger-soft hover:text-danger" onclick={removeGroup}>
				<IconTrash class="size-4" />
				Delete group
			</Button>
		</SettingsRow>
	{/if}
</SettingsGroup>
