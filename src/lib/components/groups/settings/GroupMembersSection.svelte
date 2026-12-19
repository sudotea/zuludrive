<script lang="ts">
	import IconX from '~icons/ph/x';
	import { errorMessage } from '$lib/api/client';
	import {
		addGroupMember,
		fetchGroupMembers,
		removeGroupMember,
		setGroupMemberRole,
		type Group,
		type GroupMember,
		type GroupRole
	} from '$lib/api/people';
	import { session } from '$lib/stores/session.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import UserAvatar from '$lib/components/UserAvatar.svelte';

	let { group, onchanged }: { group: Group; onchanged: () => void } = $props();

	let members = $state<GroupMember[]>([]);
	let isLoading = $state(true);
	let newMemberEmail = $state('');
	let newMemberRole = $state<GroupRole>('member');
	let actionError = $state('');

	const isManager = $derived(group.role === 'manager');

	$effect(() => {
		const groupId = group.id;
		isLoading = true;
		fetchGroupMembers(groupId)
			.then((loaded) => (members = loaded))
			.catch((error: unknown) => (actionError = errorMessage(error)))
			.finally(() => (isLoading = false));
	});

	async function runAction(action: () => Promise<void>) {
		actionError = '';
		try {
			await action();
			onchanged();
		} catch (error) {
			actionError = errorMessage(error);
		}
	}

	function handleAdd(event: SubmitEvent) {
		event.preventDefault();
		const email = newMemberEmail.trim();
		if (!email) return;
		runAction(async () => {
			members = await addGroupMember(group.id, email, newMemberRole);
			newMemberEmail = '';
		});
	}

	function changeRole(member: GroupMember, role: GroupRole) {
		runAction(async () => {
			members = await setGroupMemberRole(group.id, member.user_id, role);
		});
	}

	function remove(member: GroupMember) {
		runAction(async () => {
			await removeGroupMember(group.id, member.user_id);
			members = members.filter((existing) => existing.user_id !== member.user_id);
		});
	}
</script>

{#if isManager}
	<SettingsGroup title="Add people" description="They get access to the group folder right away">
		<form class="flex flex-col gap-1.5 px-2 py-2 sm:flex-row" onsubmit={handleAdd}>
			<input
				type="email"
				bind:value={newMemberEmail}
				placeholder="Email address"
				aria-label="New member email"
				class="{INPUT_CLASS} min-w-0 flex-1"
			/>
			<select bind:value={newMemberRole} class="{INPUT_CLASS} sm:w-32" aria-label="New member role">
				<option value="member">Member</option>
				<option value="manager">Manager</option>
			</select>
			<Button type="submit" variant="primary">Add</Button>
		</form>
	</SettingsGroup>
{/if}

<SettingsGroup title="Members" description="{members.length || group.member_count} in this group. Managers can change the group and its members">
	{#if isLoading}
		<div class="space-y-1.5 p-1">
			<Skeleton class="h-11 w-full rounded-md" />
			<Skeleton class="h-11 w-full rounded-md" />
		</div>
	{:else}
		<ul class="space-y-0.5">
			{#each members as member (member.user_id)}
				{@const isSelf = member.user_id === session.user?.id}
				<li class="flex items-center gap-3 rounded-sm px-2 py-1.5 hover:bg-subtle">
					<UserAvatar name={member.display_name || member.email} avatarUrl={member.avatar_url} size="medium" />
					<div class="min-w-0 flex-1">
						<p class="truncate font-medium">
							{member.display_name}{#if isSelf}<span class="ml-1.5 text-xs font-normal text-ink-faint">You</span>{/if}
						</p>
						<p class="truncate font-mono text-[11px] text-ink-faint">{member.email}</p>
					</div>
					{#if isManager}
						<select
							value={member.role}
							class="{INPUT_CLASS} w-auto"
							aria-label="Role for {member.display_name}"
							onchange={(event) => changeRole(member, event.currentTarget.value as GroupRole)}
						>
							<option value="member">Member</option>
							<option value="manager">Manager</option>
						</select>
						{#if !isSelf}
							<button
								type="button"
								class="rounded-md p-1.5 text-ink-faint hover:bg-danger-soft hover:text-danger"
								aria-label="Remove {member.display_name}"
								title="Remove"
								onclick={() => remove(member)}
							>
								<IconX class="size-4" />
							</button>
						{/if}
					{:else}
						<span class="rounded-sm bg-subtle px-1.5 py-px font-mono text-[10px] text-ink-muted uppercase">{member.role}</span>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
	{#if actionError}
		<div class="px-2 pb-1"><FormError message={actionError} /></div>
	{/if}
</SettingsGroup>
