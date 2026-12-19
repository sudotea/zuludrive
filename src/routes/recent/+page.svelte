<script lang="ts">
	import IconClock from '~icons/ph/clock-counter-clockwise-duotone';
	import { fetchRecent } from '$lib/api/nodes';
	import CollectionView from '$lib/components/files/CollectionView.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
</script>

<PageHead title={'Recent'} description={'Files you opened or changed lately'} />

<CollectionView
	title="Recent"
	description="Files you changed most recently"
	emptyIcon={IconClock}
	emptyTitle="No recent files"
	emptyDescription="Files you upload or change show up here"
	canEdit={true}
	load={fetchRecent}
/>
