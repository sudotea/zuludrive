<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import IconChartPie from '~icons/ph/chart-pie-slice';
	import IconInfo from '~icons/ph/info';
	import IconTrash from '~icons/ph/trash';
	import IconUsers from '~icons/ph/users-three';
	import { errorMessage } from '$lib/api/client';
	import { fetchGroups, type Group } from '$lib/api/people';
	import PageHead from '$lib/components/PageHead.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import SectionedPage from '$lib/components/ui/SectionedPage.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import GroupGeneralSection from './GroupGeneralSection.svelte';
	import GroupMembersSection from './GroupMembersSection.svelte';
	import GroupStorageSection from './GroupStorageSection.svelte';
	import GroupTrashSection from './GroupTrashSection.svelte';

	let { groupId }: { groupId: string } = $props();

	type SectionId = 'general' | 'members' | 'storage' | 'trash';

	const sections = [
		{ id: 'general', label: 'General', icon: IconInfo, description: 'Name, description, icon and color' },
		{ id: 'members', label: 'Members', icon: IconUsers, description: 'Who is in this group and what they can do' },
		{ id: 'storage', label: 'Storage', icon: IconChartPie, description: 'How much space the group folder uses' },
		{ id: 'trash', label: 'Trash', icon: IconTrash, description: 'What happens to files deleted from this group' }
	] satisfies { id: SectionId; label: string; icon: typeof IconInfo; description: string }[];

	let group = $state<Group | null>(null);
	let loadError = $state('');

	const activeSection = $derived.by<SectionId>(() => {
		const requested = page.url.searchParams.get('section');
		return sections.some((section) => section.id === requested) ? (requested as SectionId) : 'general';
	});

	async function load() {
		try {
			const found = (await fetchGroups()).find((candidate) => candidate.id === groupId);
			group = found ?? null;
			loadError = found ? '' : 'This group was not found, or you are no longer a member';
		} catch (error) {
			loadError = errorMessage(error);
		}
	}

	onMount(load);

	function selectSection(section: SectionId) {
		goto(`?section=${section}`, { replaceState: true, noScroll: true, keepFocus: true });
	}
</script>

<PageHead title="{group?.name ?? 'Group'} settings" description="Group details, members and storage" />

<SectionedPage title={group ? `${group.name} settings` : 'Group settings'} icon={IconUsers} {sections} activeId={activeSection} onselect={selectSection}>
	{#if loadError}
		<FormError message={loadError} />
	{:else if !group}
		<Skeleton class="h-40 w-full rounded-md" />
	{:else if activeSection === 'general'}
		<GroupGeneralSection {group} onchanged={load} />
	{:else if activeSection === 'members'}
		<GroupMembersSection {group} onchanged={load} />
	{:else if activeSection === 'storage'}
		<GroupStorageSection {group} />
	{:else}
		<GroupTrashSection {group} onchanged={load} />
	{/if}
</SectionedPage>
