<script lang="ts">
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	const MAX_NAME_CHARACTERS = 80;

	type Props = {
		open: boolean;
		initialName: string;
		canEdit: boolean;
		onsave: (name: string) => void;
		onclose: () => void;
	};

	let { open, initialName, canEdit, onsave, onclose }: Props = $props();

	let name = $state('');

	$effect.pre(() => {
		if (open) name = initialName;
	});

	function submit(event: SubmitEvent) {
		event.preventDefault();
		const cleaned = name.trim().replace(/\s+/g, ' ');
		if (cleaned) onsave(cleaned);
	}
</script>

<Dialog {open} title="What's your name?" {onclose}>
	<form id="guest-name-form" class="space-y-2" onsubmit={submit}>
		<p class="text-[13px] text-ink-muted">
			Your name is shown next to your comments{canEdit ? ', suggestions and edits' : ' and suggestions'}. It is only asked once on this device.
		</p>
		<input
			bind:value={name}
			maxlength={MAX_NAME_CHARACTERS}
			autocomplete="name"
			placeholder="Your name"
			aria-label="Your name"
			class={INPUT_CLASS}
		/>
	</form>

	{#snippet footer()}
		<Button type="submit" form="guest-name-form" variant="primary" disabled={!name.trim()}>Continue</Button>
	{/snippet}
</Dialog>
