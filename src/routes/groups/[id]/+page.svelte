<script lang="ts">
	import { page } from '$app/state';
	import { groupRootId } from '$lib/api/nodes';
	import FolderView from '$lib/components/files/FolderView.svelte';

	const folderId = $derived(groupRootId(page.params.id ?? ''));
</script>

{#key folderId}
	<FolderView {folderId} />
{/key}
