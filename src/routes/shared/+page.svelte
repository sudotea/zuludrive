<script lang="ts">
	import IconUsers from '~icons/ph/users-duotone';
	import { fetchSharedByMe, fetchSharedWithMe } from '$lib/api/nodes';
	import CollectionView from '$lib/components/files/CollectionView.svelte';

	type SharedTab = 'with-me' | 'by-me';

	const tabs: { id: SharedTab; label: string }[] = [
		{ id: 'with-me', label: 'With me' },
		{ id: 'by-me', label: 'By me' }
	];

	let activeTab = $state<SharedTab>('with-me');

	const isWithMe = $derived(activeTab === 'with-me');
	const loadItems = $derived(isWithMe ? fetchSharedWithMe : fetchSharedByMe);
	import PageHead from '$lib/components/PageHead.svelte';
</script>

<PageHead title={'Shared'} description={'Files shared with you and links you created'} />

<CollectionView
	title="Shared"
	description={isWithMe
		? 'Files and folders other people shared with you'
		: 'Files and folders you shared with people or by link'}
	emptyIcon={IconUsers}
	emptyTitle={isWithMe ? 'Nothing shared with you yet' : 'You have not shared anything yet'}
	emptyDescription={isWithMe
		? 'When someone shares a file or folder with you, it shows up here'
		: 'Right-click a file or folder and choose Share'}
	canEdit={!isWithMe}
	load={loadItems}
>
	{#snippet headerControls()}
		<div class="flex rounded-md border border-line p-0.5" role="tablist" aria-label="Shared items">
			{#each tabs as tab (tab.id)}
				<button
					type="button"
					role="tab"
					aria-selected={activeTab === tab.id}
					class="rounded-sm px-2 py-0.5 text-xs font-medium {activeTab === tab.id
						? 'bg-accent-soft text-accent'
						: 'text-ink-faint hover:bg-subtle hover:text-ink'}"
					onclick={() => (activeTab = tab.id)}
				>
					{tab.label}
				</button>
			{/each}
		</div>
	{/snippet}
</CollectionView>
