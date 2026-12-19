<script lang="ts">
	import IconDownload from '~icons/ph/download-simple';
	import IconFolderInput from '~icons/ph/folders';
	import IconTrash from '~icons/ph/trash';
	import IconX from '~icons/ph/x';

	type Props = {
		count: number;
		canEdit: boolean;
		ondownload: () => void;
		onmove: () => void;
		ontrash: () => void;
		onclear: () => void;
	};

	let { count, canEdit, ondownload, onmove, ontrash, onclear }: Props = $props();

	const actionClass =
		'inline-flex h-6 items-center gap-1.5 rounded-sm px-2 text-xs font-medium text-ink-muted hover:bg-surface hover:text-ink';
</script>

<div class="mx-2 mb-1 flex h-8 shrink-0 items-center gap-0.5 rounded-md bg-accent-soft px-1 sm:mx-3">
	<button
		type="button"
		class="rounded-sm p-1 text-ink-muted hover:bg-surface hover:text-ink"
		aria-label="Clear selection"
		onclick={onclear}
	>
		<IconX class="size-4" />
	</button>
	<span class="mr-auto font-mono text-xs font-semibold text-accent sm:mr-2">{count} selected</span>

	<button type="button" class={actionClass} onclick={ondownload} aria-label="Download" title="Download">
		<IconDownload class="size-4" />
		<span class="hidden sm:inline">Download</span>
	</button>
	{#if canEdit}
		<button type="button" class={actionClass} onclick={onmove} aria-label="Move" title="Move">
			<IconFolderInput class="size-4" />
			<span class="hidden sm:inline">Move</span>
		</button>
		<button
			type="button"
			class="{actionClass} hover:text-danger"
			onclick={ontrash}
			aria-label="Move to trash"
			title="Move to trash"
		>
			<IconTrash class="size-4" />
			<span class="hidden sm:inline">Trash</span>
		</button>
	{/if}
</div>
