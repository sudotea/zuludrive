<script lang="ts">
	import { untrack } from 'svelte';
	import IconImages from '~icons/ph/images-duotone';
	import { errorMessage } from '$lib/api/client';
	import { fetchPhotos, type NodeView } from '$lib/api/nodes';
	import { openItem } from '$lib/files/item-actions';
	import { groupByMonth } from '$lib/files/photo-months';
	import { formatBytes, formatTimestamp } from '$lib/format';
	import { photoView, type PhotoLayout } from '$lib/stores/photo-view.svelte';
	import FileIcon from '$lib/components/files/FileIcon.svelte';
	import PhotosToolbar from './PhotosToolbar.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import Thumbnail from '$lib/components/files/Thumbnail.svelte';

	const SKELETON_TILES = 18;
	const LOAD_AHEAD_MARGIN = '600px';

	let photos = $state<NodeView[]>([]);
	let nextCursor = $state<string | null>(null);
	let hasMore = $state(true);
	let isLoading = $state(false);
	let isFirstLoad = $state(true);
	let loadError = $state('');
	let sentinel = $state<HTMLDivElement>();
	let scroller = $state<HTMLDivElement>();

	const months = $derived(groupByMonth(photos));
	const GRID_CLASSES: Record<Exclude<PhotoLayout, 'list'>, string> = {
		small: 'grid-cols-4 sm:grid-cols-[repeat(auto-fill,minmax(6rem,1fr))]',
		medium: 'grid-cols-3 sm:grid-cols-[repeat(auto-fill,minmax(9rem,1fr))]',
		large: 'grid-cols-2 sm:grid-cols-[repeat(auto-fill,minmax(15rem,1fr))]'
	};
	const gridClass = $derived(photoView.layout === 'list' ? GRID_CLASSES.medium : GRID_CLASSES[photoView.layout]);
	let loadedFilters = '';

	let generation = 0;

	async function loadMore() {
		if (isLoading || !hasMore) return;
		const requestGeneration = generation;
		isLoading = true;
		try {
			const page = await fetchPhotos(photoView.filters, nextCursor);
			if (requestGeneration !== generation) return;
			photos = [...photos, ...page.items];
			nextCursor = page.next_cursor ?? null;
			hasMore = nextCursor !== null;
			loadError = '';
		} catch (error) {
			if (requestGeneration !== generation) return;
			loadError = errorMessage(error);
			hasMore = false;
		} finally {
			if (requestGeneration === generation) {
				isLoading = false;
				isFirstLoad = false;
			}
		}
	}

	$effect(() => {
		const filters = JSON.stringify(photoView.filters);
		if (filters === loadedFilters) return;
		loadedFilters = filters;
		generation += 1;
		isLoading = false;
		photos = [];
		nextCursor = null;
		hasMore = true;
		isFirstLoad = true;
		loadError = '';
		untrack(loadMore);
	});

	$effect(() => {
		photos.length;
		if (!sentinel || !scroller) return;
		const observer = new IntersectionObserver(
			(entries) => {
				if (entries.some((entry) => entry.isIntersecting)) loadMore();
			},
			{ root: scroller, rootMargin: LOAD_AHEAD_MARGIN }
		);
		observer.observe(sentinel);
		return () => observer.disconnect();
	});
</script>

<section class="flex h-full flex-col" aria-label="Photos">
	<div class="mb-1 flex shrink-0 items-center gap-2 bg-canvas px-3 py-2 sm:px-4">
		<div class="flex min-w-0 flex-1 items-center gap-1.5">
			<a href="/" class="shrink-0 rounded-sm px-1 py-0.5 font-mono text-[13px] font-semibold tracking-tighter text-ink-muted hover:bg-subtle hover:text-ink">
				Z:<span class="text-accent">//</span>
			</a>
			<IconImages class="size-4 shrink-0 text-accent" />
			<h1 class="truncate text-[15px] font-semibold tracking-tight">Photos</h1>
			<span class="hidden truncate text-xs text-ink-faint lg:inline">Your photos and videos by upload month</span>
		</div>
		{#if photos.length > 0}
			<span class="hidden font-mono text-[11px] text-ink-faint tabular-nums sm:inline" translate="no">
				{photos.length}{hasMore ? '+' : ''}
			</span>
		{/if}
	</div>

	<PhotosToolbar />

	<div bind:this={scroller} class="min-h-0 flex-1 overflow-y-auto px-3 pb-24 sm:px-4">
		{#if loadError && photos.length === 0}
			<FormError message={loadError} />
		{:else if isFirstLoad}
			<div class="grid gap-1 {gridClass}">
				{#each Array.from({ length: SKELETON_TILES }, (_, index) => index) as tile (tile)}
					<Skeleton class="aspect-square w-full rounded-md" />
				{/each}
			</div>
		{:else if photos.length === 0}
			<EmptyState
				icon={IconImages}
				title={photoView.kind === 'all' && !photoView.starredOnly ? 'No photos yet' : 'Nothing matches these filters'}
				description={photoView.kind === 'all' && !photoView.starredOnly ? 'Photos and videos you upload show up here' : 'Try showing all photos and videos'}
			/>
		{:else}
			{#each months as month (month.key)}
				<h2 class="sticky top-0 z-10 bg-canvas py-2 text-[12px] font-semibold text-ink-muted">{month.label}</h2>
				{#if photoView.layout === 'list'}
					<ul class="mb-4 divide-y divide-line rounded-md border border-line bg-surface">
						{#each month.photos as photo (photo.id)}
							<li>
								<button
									type="button"
									class="flex w-full items-center gap-3 px-2 py-1.5 text-left hover:bg-subtle focus-visible:outline-2 focus-visible:outline-accent"
									title={photo.name}
									onclick={() => openItem(photo, photos)}
								>
									<span class="relative flex size-10 shrink-0 items-center justify-center overflow-hidden rounded-sm bg-subtle">
										<Thumbnail file={photo} compact />
									</span>
									<FileIcon category={photo.category} class="hidden size-4 shrink-0 sm:block" />
									<span class="min-w-0 flex-1 truncate text-[13px]" translate="no">{photo.name}</span>
									<span class="hidden w-20 text-right font-mono text-[11px] text-ink-faint sm:block" translate="no">
										{formatBytes(photo.size_bytes)}
									</span>
									<span class="w-28 text-right font-mono text-[11px] text-ink-faint" translate="no">
										{formatTimestamp(photo.created_at)}
									</span>
								</button>
							</li>
						{/each}
					</ul>
				{:else}
					<div class="mb-4 grid gap-1 {gridClass}">
						{#each month.photos as photo (photo.id)}
							<button
								type="button"
								class="relative flex aspect-square items-center justify-center overflow-hidden rounded-md bg-subtle outline-accent focus-visible:outline-2"
								aria-label="Open {photo.name}"
								title={photo.name}
								onclick={() => openItem(photo, photos)}
							>
								<Thumbnail file={photo} />
							</button>
						{/each}
					</div>
				{/if}
			{/each}
			{#if loadError}
				<FormError message={loadError} />
			{/if}
		{/if}
		<div bind:this={sentinel} class="h-px"></div>
	</div>
</section>
