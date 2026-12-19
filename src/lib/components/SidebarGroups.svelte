<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { groupFilesHref } from '$lib/api/nodes';
	import { fetchGroups, type Group } from '$lib/api/people';
	import GroupBadge from '$lib/components/groups/GroupBadge.svelte';

	let groups = $state<Group[]>([]);

	onMount(async () => {
		try {
			groups = await fetchGroups();
		} catch {
			groups = [];
		}
	});
</script>

{#if groups.length > 0}
	<ul class="flex flex-col gap-px pl-5" aria-label="Group folders">
		{#each groups as group (group.id)}
			{@const href = groupFilesHref(group.id)}
			{@const isActive = page.url.pathname === href}
			<li>
				<a
					{href}
					title={group.name}
					class="flex h-7 items-center gap-2 rounded-md px-2.5 text-[12px] {isActive
						? 'bg-accent-soft font-semibold text-ink'
						: 'text-ink-muted hover:bg-subtle hover:text-ink'}"
					aria-current={isActive ? 'page' : undefined}
				>
					<span class="[&>span]:size-4 [&>span]:rounded-sm"><GroupBadge icon={group.icon} color={group.color} /></span>
					<span class="min-w-0 flex-1 truncate" translate="no">{group.name}</span>
				</a>
			</li>
		{/each}
	</ul>
{/if}
