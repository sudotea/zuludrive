<script lang="ts">
	import { page } from '$app/state';
	import GroupSettingsView from '$lib/components/groups/settings/GroupSettingsView.svelte';

	const groupId = $derived(page.params.id ?? '');
</script>

{#key groupId}
	<GroupSettingsView {groupId} />
{/key}
