<script lang="ts">
	import { layout, type ViewMode } from '$lib/stores/layout.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	const LIST_ROW_COUNT = 9;
	const FOLDER_CARD_COUNT = 4;
	const FILE_CARD_COUNT = 8;
	const NAME_WIDTHS = ['w-48', 'w-36', 'w-56', 'w-40', 'w-28', 'w-52', 'w-44', 'w-32', 'w-60'];

	let { viewMode }: { viewMode?: ViewMode } = $props();

	const mode = $derived(viewMode ?? layout.viewMode);
	const listRows = Array.from({ length: LIST_ROW_COUNT }, (_, index) => index);
	const folderCards = Array.from({ length: FOLDER_CARD_COUNT }, (_, index) => index);
	const fileCards = Array.from({ length: FILE_CARD_COUNT }, (_, index) => index);
</script>

<div role="status" aria-live="polite" aria-label="Loading" class="h-full overflow-hidden px-3 pt-1 sm:px-6">
	<span class="sr-only">Loading</span>

	{#if mode === 'grid'}
		<Skeleton class="mb-3 ml-1 h-3 w-16" />
		<div class="mb-6 grid grid-cols-1 gap-2 sm:grid-cols-[repeat(auto-fill,minmax(14rem,1fr))]">
			{#each folderCards as card (card)}
				<div class="flex h-12 items-center gap-3 rounded-md border border-line px-3">
					<Skeleton class="size-5 shrink-0" />
					<Skeleton class="h-3 {NAME_WIDTHS[card]} max-w-full" />
				</div>
			{/each}
		</div>

		<Skeleton class="mb-3 ml-1 h-3 w-12" />
		<div class="grid grid-cols-2 gap-3 sm:grid-cols-[repeat(auto-fill,minmax(12rem,1fr))]">
			{#each fileCards as card (card)}
				<div class="overflow-hidden rounded-md border border-line">
					<Skeleton class="aspect-[4/3] w-full rounded-none" />
					<div class="flex items-center gap-2 p-2.5">
						<Skeleton class="size-4 shrink-0" />
						<div class="min-w-0 flex-1 space-y-1.5">
							<Skeleton class="h-3 w-4/5" />
							<Skeleton class="h-2.5 w-1/2" />
						</div>
					</div>
				</div>
			{/each}
		</div>
	{:else}
		<div class="flex gap-4 py-3 pr-2 pl-3">
			<Skeleton class="h-2.5 w-12" />
			<div class="flex-1"></div>
			<Skeleton class="hidden h-2.5 w-16 sm:block" />
			<Skeleton class="hidden h-2.5 w-10 sm:block" />
		</div>
		{#each listRows as row (row)}
			<div class="flex items-center gap-4 py-3 pr-2 pl-3">
				<Skeleton class="size-5 shrink-0" />
				<div class="min-w-0 flex-1 space-y-1.5">
					<Skeleton class="h-3 {NAME_WIDTHS[row]} max-w-full" />
					<Skeleton class="h-2.5 w-24 sm:hidden" />
				</div>
				<Skeleton class="hidden h-3 w-20 sm:block" />
				<Skeleton class="hidden h-3 w-12 sm:block" />
			</div>
		{/each}
	{/if}
</div>
