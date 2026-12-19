<script lang="ts">
	import { page } from '$app/state';
	import IconTag from '~icons/ph/tag-duotone';
	import { fetchTagItems } from '$lib/api/tags';
	import CollectionView from '$lib/components/files/CollectionView.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
	import { tags } from '$lib/stores/tags.svelte';

	const tagId = $derived(page.params.id ?? '');
	const tag = $derived(tags.list.find((candidate) => candidate.id === tagId));
	const loadItems = $derived.by(() => {
		const currentTagId = tagId;
		return () => fetchTagItems(currentTagId);
	});
</script>

<PageHead title={tag ? `Tag: ${tag.name}` : 'Tag'} description="Items you tagged" />

{#key tagId}
	<CollectionView
		title={tag?.name ?? 'Tag'}
		description="Items you tagged"
		emptyIcon={IconTag}
		emptyTitle="Nothing has this tag"
		emptyDescription="Right-click a file or folder and choose Tags to add it"
		canEdit={true}
		load={loadItems}
	/>
{/key}
