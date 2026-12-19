<script lang="ts">
	import { onMount } from 'svelte';
	import IconPlus from '~icons/ph/plus-bold';
	import IconUsersDuotone from '~icons/ph/users-three-duotone';
	import IconUsers from '~icons/ph/users-three';
	import { errorMessage } from '$lib/api/client';
	import { createGroup, fetchGroups, type Group } from '$lib/api/people';
	import { formatDateTime } from '$lib/format';
	import { toasts } from '$lib/stores/toasts.svelte';
	import NameDialog from '$lib/components/files/NameDialog.svelte';
	import ItemsSkeleton from '$lib/components/files/ItemsSkeleton.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';

	let groups = $state<Group[]>([]);
	let isLoading = $state(true);
	let loadError = $state('');
	let isCreateOpen = $state(false);

	async function load() {
		try {
			groups = await fetchGroups();
			loadError = '';
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	onMount(load);

	async function handleCreate(name: string) {
		const group = await createGroup(name);
		toasts.show(`Created ${group.name}`);
		await goto(groupSettingsHref(group.id));
	}
	import GroupBadge from './GroupBadge.svelte';
	import IconGear from '~icons/ph/gear';
	import { groupFilesHref, groupSettingsHref } from '$lib/api/nodes';
	import { goto } from '$app/navigation';
</script>

<section class="flex h-full flex-col" aria-label="Groups">
	<div class="mb-1 flex shrink-0 items-center gap-2 bg-canvas px-3 py-2 sm:px-4">
		<div class="flex min-w-0 flex-1 items-center gap-1.5">
			<a
				href="/"
				class="shrink-0 rounded-sm px-1 py-0.5 font-mono text-[13px] font-semibold tracking-tighter text-ink-muted hover:bg-subtle hover:text-ink"
			>
				Z:<span class="text-accent">//</span>
			</a>
			<IconUsers class="size-4 shrink-0 text-accent" />
			<h1 class="truncate text-[15px] font-semibold tracking-tight">Groups</h1>
			<span class="hidden truncate text-xs text-ink-faint lg:inline">Share with many people at once</span>
		</div>
		<Button variant="primary" onclick={() => (isCreateOpen = true)}>
			<IconPlus class="size-4" />
			<span class="hidden sm:inline">New group</span>
		</Button>
	</div>

	<div class="min-h-0 flex-1 overflow-y-auto px-2 pb-24 sm:px-3">
		{#if loadError}
			<FormError message={loadError} />
		{:else if isLoading}
			<ItemsSkeleton viewMode="list" />
		{:else if groups.length === 0}
			<EmptyState
				icon={IconUsersDuotone}
				title="No groups yet"
				description="Create a group to share files with several people at once"
			>
				{#snippet actions()}
					<Button variant="primary" onclick={() => (isCreateOpen = true)}>
						<IconPlus class="size-4" />
						New group
					</Button>
				{/snippet}
			</EmptyState>
		{:else}
			<ul class="space-y-0.5 pt-0.5">
				{#each groups as group (group.id)}
					<li class="flex items-center gap-1 rounded-md hover:bg-subtle">
						<a href={groupFilesHref(group.id)} class="flex min-w-0 flex-1 items-center gap-3 px-2.5 py-2">
							<GroupBadge icon={group.icon} color={group.color} />
							<span class="min-w-0 flex-1">
								<span class="block truncate font-medium">{group.name}</span>
								<span class="block truncate text-[11px] text-ink-faint">
									{group.description ||
										`${group.member_count} member${group.member_count === 1 ? '' : 's'}, created ${formatDateTime(group.created_at)}`}
								</span>
							</span>
							<span
								class="rounded-sm px-1.5 py-0.5 font-mono text-[10px] uppercase {group.role === 'manager'
									? 'bg-accent-soft text-accent'
									: 'bg-subtle text-ink-faint'}"
							>
								{group.role}
							</span>
						</a>
						<a
							href={groupSettingsHref(group.id)}
							class="mr-1.5 rounded-md p-1.5 text-ink-faint hover:bg-surface hover:text-ink"
							aria-label="Settings and members of {group.name}"
							title="Settings and members"
						>
							<IconGear class="size-4" />
						</a>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
</section>

<NameDialog
	open={isCreateOpen}
	title="New group"
	submitLabel="Create"
	initialValue=""
	onsubmit={handleCreate}
	onclose={() => (isCreateOpen = false)}
/>

