<script lang="ts">
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';

	type Props = {
		open: boolean;
		isBusy: boolean;
		onoverwrite: () => void;
		onsavecopy?: () => void;
		onloadlatest: () => void;
		onclose: () => void;
	};

	let { open, isBusy, onoverwrite, onsavecopy, onloadlatest, onclose }: Props = $props();
</script>

<Dialog {open} title="Someone else saved this file" {onclose}>
	<p class="mb-4 text-ink-muted">
		A newer version was saved while you were editing. Choose what to do with your changes. Nothing is lost either way: older versions stay in the
		version history.
	</p>
	<div class="space-y-2">
		{#if onsavecopy}
			<button type="button" class="w-full rounded-md border border-line px-3 py-2.5 text-left hover:bg-subtle" disabled={isBusy} onclick={onsavecopy}>
				<span class="block font-medium">Save mine as a copy</span>
				<span class="block text-xs text-ink-faint">Keeps both. Your text goes into a new file next to this one.</span>
			</button>
		{/if}
		<button type="button" class="w-full rounded-md border border-line px-3 py-2.5 text-left hover:bg-subtle" disabled={isBusy} onclick={onoverwrite}>
			<span class="block font-medium">Save mine as the newest version</span>
			<span class="block text-xs text-ink-faint">Their version stays available in the version history.</span>
		</button>
		<button type="button" class="w-full rounded-md border border-line px-3 py-2.5 text-left hover:bg-subtle" disabled={isBusy} onclick={onloadlatest}>
			<span class="block font-medium">Throw mine away and open theirs</span>
			<span class="block text-xs text-ink-faint">Your unsaved changes are discarded.</span>
		</button>
	</div>

	{#snippet footer()}
		<Button onclick={onclose}>Keep editing</Button>
	{/snippet}
</Dialog>
