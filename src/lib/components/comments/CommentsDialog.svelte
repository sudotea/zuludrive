<script lang="ts">
	import type { NodeView } from '$lib/api/nodes';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import CommentsPanel from './CommentsPanel.svelte';

	let { item, onclose }: { item: NodeView | null; onclose: () => void } = $props();
</script>

<Dialog open={item !== null} title={item ? `Comments on ${item.name}` : 'Comments'} {onclose} size="lg">
	{#if item}
		<div class="max-h-[65vh] overflow-y-auto pr-1">
			<CommentsPanel {item} />
		</div>
	{/if}

	{#snippet footer()}
		<Button variant="primary" onclick={onclose}>Done</Button>
	{/snippet}
</Dialog>
