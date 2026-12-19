<script lang="ts">
	import type { NodeView } from '$lib/api/nodes';
	import { memberEditorBackend } from '$lib/files/editor-backend';
	import ShareDialog from '$lib/components/sharing/ShareDialog.svelte';
	import EditorWorkspace from './EditorWorkspace.svelte';

	let { fileId }: { fileId: string } = $props();

	let sharedNode = $state<NodeView | null>(null);
</script>

{#key fileId}
	<EditorWorkspace backend={memberEditorBackend(fileId)} showBackLink onshare={(file) => (sharedNode = file)} />
{/key}

<ShareDialog node={sharedNode} onclose={() => (sharedNode = null)} />
