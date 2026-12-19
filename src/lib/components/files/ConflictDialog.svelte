<script lang="ts">
	import type { OnConflict } from '$lib/api/nodes';
	import { uploads } from '$lib/stores/uploads.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';

	let applyToAll = $state(false);

	const conflict = $derived(uploads.pendingConflict);

	function resolve(choice: OnConflict) {
		if (conflict) {
			uploads.resolveConflict(conflict.id, choice, applyToAll);
		}
		applyToAll = false;
	}

	function cancelUpload() {
		if (conflict) {
			uploads.cancel(conflict.id);
		}
	}
</script>

<Dialog open={conflict !== undefined} title="File already exists" onclose={cancelUpload}>
	<p class="text-ink-muted">
		An item named <span class="font-medium">{conflict?.name}</span> already exists in this folder.
	</p>
	<label class="mt-4 flex items-center gap-2 text-ink-muted">
		<input type="checkbox" bind:checked={applyToAll} class="accent-accent" />
		Apply to all conflicts in this upload
	</label>

	{#snippet footer()}
		<Button onclick={() => resolve('skip')}>Skip</Button>
		<Button onclick={() => resolve('keep_both')}>Keep both</Button>
		<Button variant="primary" onclick={() => resolve('replace')}>Replace</Button>
	{/snippet}
</Dialog>
