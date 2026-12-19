<script lang="ts">
	import IconCopy from '~icons/ph/copy';
	import IconDownload from '~icons/ph/download-simple';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';

	let { codes }: { codes: string[] } = $props();

	const codesText = $derived(codes.join('\n'));

	async function copyCodes() {
		await navigator.clipboard.writeText(codesText);
		toasts.show('Recovery codes copied');
	}

	function downloadCodes() {
		const file = new Blob([`ZuluDrive recovery codes\n\n${codesText}\n`], { type: 'text/plain' });
		const link = document.createElement('a');
		link.href = URL.createObjectURL(file);
		link.download = 'zuludrive-recovery-codes.txt';
		link.click();
		URL.revokeObjectURL(link.href);
	}
</script>

<div class="space-y-2.5">
	<p class="text-ink-muted">
		Save these somewhere safe. Each code works once and lets you sign in if you lose your phone. They will not be shown
		again.
	</p>
	<ul class="grid grid-cols-2 gap-x-4 gap-y-1 rounded-md border border-line bg-field p-3 font-mono text-[13px] tabular-nums">
		{#each codes as code (code)}
			<li>{code}</li>
		{/each}
	</ul>
	<div class="flex flex-wrap gap-1.5">
		<Button onclick={copyCodes}>
			<IconCopy class="size-4" />
			Copy
		</Button>
		<Button onclick={downloadCodes}>
			<IconDownload class="size-4" />
			Download
		</Button>
	</div>
</div>
