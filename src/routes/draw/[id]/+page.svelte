<script lang="ts">
	import { page } from '$app/state';
	import DrawingEditor from '$lib/components/drawing/DrawingEditor.svelte';

	const fileId = $derived(page.params.id ?? '');
</script>

{#key fileId}
	<DrawingEditor {fileId} />
{/key}
