<script lang="ts">
	import { page } from '$app/state';
	import GroupTrashView from '$lib/components/groups/GroupTrashView.svelte';

	const groupId = $derived(page.params.id ?? '');
</script>

{#key groupId}
	<GroupTrashView {groupId} />
{/key}
