<script lang="ts">
	import IconX from '~icons/ph/x';
	import type { SearchChip } from '$lib/files/search-options';

	type Props = {
		chip: SearchChip;
		onedit: () => void;
		onremove: () => void;
	};

	let { chip, onedit, onremove }: Props = $props();
</script>

<span class="flex h-6 shrink-0 items-center gap-0.5 rounded-sm border border-line bg-subtle pr-0.5 pl-1.5 text-[12px]">
	<button type="button" class="flex max-w-48 items-center gap-1" title="Change {chip.key}:" onclick={onedit}>
		<span class="font-medium">{chip.key}:</span>
		<span class="truncate text-ink-muted">{chip.value}</span>
	</button>
	<button
		type="button"
		class="rounded-sm p-0.5 text-ink-faint hover:bg-surface hover:text-ink"
		aria-label="Remove {chip.key} filter"
		onclick={onremove}
	>
		<IconX class="size-3" />
	</button>
</span>
