<script lang="ts">
	import { page } from '$app/state';
	import { ROOT_ID } from '$lib/api/nodes';
	import FolderView from '$lib/components/files/FolderView.svelte';

	const folderId = $derived(page.params.id ?? ROOT_ID);
</script>

<FolderView {folderId} />
