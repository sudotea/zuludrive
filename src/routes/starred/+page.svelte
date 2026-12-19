<script lang="ts">
	import IconStar from '~icons/ph/star-duotone';
	import { fetchStarred } from '$lib/api/nodes';
	import CollectionView from '$lib/components/files/CollectionView.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
</script>

<PageHead title={'Starred'} description={'Files and folders you starred'} />

<CollectionView
	title="Starred"
	description="Files and folders you marked with a star"
	emptyIcon={IconStar}
	emptyTitle="No starred items"
	emptyDescription="Right-click any file or folder and choose Add to Starred"
	canEdit={true}
	load={fetchStarred}
/>
