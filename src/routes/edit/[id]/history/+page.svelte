<script lang="ts">
	import { page } from '$app/state';
	import VersionHistoryPage from '$lib/components/versions/VersionHistoryPage.svelte';

	const fileId = $derived(page.params.id ?? '');
</script>

{#key fileId}
	<VersionHistoryPage {fileId} />
{/key}
