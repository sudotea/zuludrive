<script lang="ts">
	import IconCopy from '~icons/ph/copy';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';

	type Props = {
		userName: string;
		temporaryPassword: string | null;
		onclose: () => void;
	};

	let { userName, temporaryPassword, onclose }: Props = $props();

	async function copyPassword() {
		if (!temporaryPassword) return;
		await navigator.clipboard.writeText(temporaryPassword);
		toasts.show('Temporary password copied');
	}
</script>

<Dialog open={temporaryPassword !== null} title="Temporary password for {userName}" {onclose}>
	<div class="space-y-3">
		<p class="text-ink-muted">
			Give this password to {userName} privately. They were signed out everywhere and will choose their own password when they
			next sign in.
		</p>
		<div class="flex items-center gap-2 rounded-md border border-line bg-field py-1.5 pr-1.5 pl-3">
			<code class="min-w-0 flex-1 font-mono text-[15px] tracking-wide break-all select-all">{temporaryPassword}</code>
			<Button onclick={copyPassword}>
				<IconCopy class="size-4" />
				Copy
			</Button>
		</div>
		<p class="text-xs text-ink-faint">This password is shown only once.</p>
	</div>

	{#snippet footer()}
		<Button variant="primary" onclick={onclose}>Done</Button>
	{/snippet}
</Dialog>
