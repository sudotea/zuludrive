<script lang="ts">
	import IconCheck from '~icons/ph/check';
	import IconCircleAlert from '~icons/ph/warning-circle';
	import IconLoader from '~icons/ph/circle-notch';
	import IconX from '~icons/ph/x';
	import { formatBytes } from '$lib/format';
	import { uploads } from '$lib/stores/uploads.svelte';

	const AUTO_DISMISS_MS = 4000;

	const progress = $derived(uploads.progress);
	const percent = $derived(
		progress.totalBytes > 0
			? Math.min(100, Math.round((progress.loadedBytes / progress.totalBytes) * 100))
			: 0
	);
	const hasFailures = $derived(progress.failedCount > 0);
	const isVisible = $derived(uploads.items.length > 0);

	const title = $derived.by(() => {
		if (uploads.isActive) {
			const currentNumber = Math.min(progress.completedCount + 1, progress.totalCount);
			return `Uploading ${currentNumber} of ${progress.totalCount}`;
		}
		if (hasFailures) {
			return `${progress.failedCount} of ${progress.totalCount} uploads failed`;
		}
		return `Uploaded ${progress.completedCount} file${progress.completedCount === 1 ? '' : 's'}`;
	});

	$effect(() => {
		if (!isVisible || uploads.isActive || hasFailures || uploads.isPanelOpen) {
			return;
		}
		const timer = setTimeout(() => uploads.clearFinished(), AUTO_DISMISS_MS);
		return () => clearTimeout(timer);
	});

	function dismiss() {
		if (uploads.isActive) {
			uploads.cancelAll();
		}
		uploads.clearFinished();
	}
</script>

{#if isVisible}
	<div
		role="status"
		aria-live="polite"
		class="pointer-events-auto w-full rounded-md border border-line bg-surface px-3 py-2 shadow-menu sm:w-80"
	>
		<div class="flex items-center gap-2">
			{#if uploads.isActive}
				<IconLoader class="size-4 shrink-0 animate-spin text-accent" />
			{:else if hasFailures}
				<IconCircleAlert class="size-4 shrink-0 text-danger" />
			{:else}
				<IconCheck class="size-4 shrink-0 text-success" />
			{/if}
			<span class="min-w-0 flex-1 truncate font-medium">{title}</span>
			<button
				type="button"
				class="rounded-sm px-1.5 py-0.5 text-xs text-accent hover:bg-subtle"
				onclick={() => uploads.togglePanel()}
			>
				{uploads.isPanelOpen ? 'Hide' : 'Details'}
			</button>
			<button
				type="button"
				class="rounded-sm p-0.5 text-ink-faint hover:bg-subtle"
				aria-label={uploads.isActive ? 'Cancel all uploads' : 'Dismiss'}
				title={uploads.isActive ? 'Cancel all' : 'Dismiss'}
				onclick={dismiss}
			>
				<IconX class="size-3.5" />
			</button>
		</div>

		{#if uploads.isActive}
			<div class="mt-2 h-1 overflow-hidden rounded-sm bg-subtle">
				<div class="h-full bg-accent transition-[width]" style="width: {percent}%"></div>
			</div>
			<p class="mt-1 text-xs text-ink-faint">
				{formatBytes(progress.loadedBytes)} of {formatBytes(progress.totalBytes)} ({percent}%)
			</p>
		{/if}
	</div>
{/if}
