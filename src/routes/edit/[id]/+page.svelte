<script lang="ts">
	import { page } from '$app/state';
	import EditorPage from '$lib/components/editor/EditorPage.svelte';

	const fileId = $derived(page.params.id ?? '');
</script>

{#key fileId}
	<EditorPage {fileId} />
{/key}
