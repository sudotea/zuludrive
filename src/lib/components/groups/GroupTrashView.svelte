<script lang="ts">
	import { onMount } from 'svelte';
	import { errorMessage } from '$lib/api/client';
	import { fetchGroups, type Group } from '$lib/api/people';
	import TrashView from '$lib/components/files/TrashView.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	let { groupId }: { groupId: string } = $props();

	let group = $state<Group | null>(null);
	let loadError = $state('');

	onMount(async () => {
		try {
			group = (await fetchGroups()).find((candidate) => candidate.id === groupId) ?? null;
			if (!group) loadError = 'This group was not found, or you are no longer a member';
		} catch (error) {
			loadError = errorMessage(error);
		}
	});
</script>

<PageHead title="{group?.name ?? 'Group'} trash" description="Files deleted from this group" />

{#if group}
	<TrashView {group} />
{:else if loadError}
	<div class="p-4"><FormError message={loadError} /></div>
{:else}
	<div class="p-4"><Skeleton class="h-40 w-full rounded-md" /></div>
{/if}
