<script lang="ts">
	import { page } from '$app/state';
	import type { OfficeMode } from '$lib/api/office';
	import OfficeEditor from '$lib/components/editor/OfficeEditor.svelte';

	const MODES: OfficeMode[] = ['edit', 'suggest', 'view'];

	const fileId = $derived(page.params.id ?? '');
	const requestedMode = $derived(page.url.searchParams.get('mode') ?? 'edit');
	const mode = $derived<OfficeMode>(MODES.find((known) => known === requestedMode) ?? 'edit');
</script>

{#key `${fileId}:${mode}`}
	<OfficeEditor {fileId} {mode} />
{/key}
