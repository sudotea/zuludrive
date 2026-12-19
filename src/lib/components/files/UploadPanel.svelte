<script lang="ts">
	import IconCheck from '~icons/ph/check';
	import IconCircleAlert from '~icons/ph/warning-circle';
	import IconX from '~icons/ph/x';
	import { formatBytes } from '$lib/format';
	import { uploads, type UploadItem } from '$lib/stores/uploads.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';

	function statusText(item: UploadItem): string {
		switch (item.status) {
			case 'queued':
				return 'Waiting';
			case 'uploading':
				return `${formatBytes(item.loaded)} of ${formatBytes(item.size)}`;
			case 'conflict':
				return 'Needs a decision';
			case 'done':
				return formatBytes(item.size);
			case 'skipped':
				return 'Skipped';
			case 'canceled':
				return 'Canceled';
			case 'error':
				return item.errorMessage;
		}
	}

	function progressPercent(item: UploadItem): number {
		if (item.size === 0) {
			return item.status === 'done' ? 100 : 0;
		}
		return Math.min(100, Math.round((item.loaded / item.size) * 100));
	}

	function isCancelable(item: UploadItem): boolean {
		return item.status === 'queued' || item.status === 'uploading' || item.status === 'conflict';
	}
</script>

<Dialog
	open={uploads.isPanelOpen && uploads.items.length > 0}
	title="Uploads"
	onclose={() => uploads.togglePanel()}
>
	<ul class="-mx-5 -my-2">
		{#each uploads.items as item (item.id)}
			<li class="px-5 py-2">
				<div class="flex items-center gap-2">
					<span class="min-w-0 flex-1 truncate">{item.name}</span>
					{#if item.status === 'done'}
						<IconCheck class="size-4 text-success" />
					{:else if item.status === 'error'}
						<IconCircleAlert class="size-4 text-danger" />
					{/if}
					{#if isCancelable(item)}
						<button
							type="button"
							class="rounded-sm p-0.5 text-ink-faint hover:bg-subtle"
							aria-label="Cancel upload of {item.name}"
							onclick={() => uploads.cancel(item.id)}
						>
							<IconX class="size-3.5" />
						</button>
					{/if}
				</div>
				{#if item.status === 'uploading'}
					<div class="mt-1 h-1 overflow-hidden rounded-sm bg-subtle">
						<div class="h-full bg-accent" style="width: {progressPercent(item)}%"></div>
					</div>
				{/if}
				<p
					class="mt-0.5 truncate text-xs {item.status === 'error'
						? 'text-danger'
						: 'text-ink-faint'}"
				>
					{statusText(item)}
				</p>
			</li>
		{/each}
	</ul>

	{#snippet footer()}
		{#if uploads.isActive}
			<Button onclick={() => uploads.cancelAll()}>Cancel all</Button>
		{:else}
			<Button onclick={() => uploads.clearFinished()}>Clear</Button>
		{/if}
		<Button variant="primary" onclick={() => uploads.togglePanel()}>Close</Button>
	{/snippet}
</Dialog>
