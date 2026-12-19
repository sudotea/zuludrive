<script lang="ts">
	import Button from './Button.svelte';
	import Dialog from './Dialog.svelte';

	type Props = {
		open: boolean;
		title: string;
		message: string;
		confirmLabel: string;
		danger?: boolean;
		onconfirm: () => Promise<void> | void;
		onclose: () => void;
	};

	let { open, title, message, confirmLabel, danger = false, onconfirm, onclose }: Props = $props();

	let isBusy = $state(false);

	async function handleConfirm() {
		isBusy = true;
		try {
			await onconfirm();
			onclose();
		} finally {
			isBusy = false;
		}
	}
</script>

<Dialog {open} {title} {onclose}>
	<p class="text-ink-muted">{message}</p>

	{#snippet footer()}
		<Button onclick={onclose} disabled={isBusy}>Cancel</Button>
		<Button variant={danger ? 'danger' : 'primary'} onclick={handleConfirm} disabled={isBusy}>
			{confirmLabel}
		</Button>
	{/snippet}
</Dialog>
