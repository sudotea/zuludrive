<script lang="ts">
	import IconImages from '~icons/ph/images-duotone';
	import IconMagnifyingGlass from '~icons/ph/magnifying-glass';
	import { errorMessage } from '$lib/api/client';
	import { searchNodes, type NodeView } from '$lib/api/nodes';
	import Thumbnail from '$lib/components/files/Thumbnail.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		open: boolean;
		onpick: (file: NodeView) => void;
		onclose: () => void;
	};

	let { open, onpick, onclose }: Props = $props();

	const SEARCH_DELAY_MS = 250;
	const RESULT_LIMIT = '60';
	const SKELETON_TILES = 12;

	let query = $state('');
	let images = $state<NodeView[]>([]);
	let isLoading = $state(false);
	let loadError = $state('');

	$effect(() => {
		if (!open) return;
		const text = query.trim();
		isLoading = true;
		const timer = setTimeout(async () => {
			try {
				const results = await searchNodes({ q: `type:image owner:anyone sort:modified ${text}`.trim(), limit: RESULT_LIMIT });
				images = results.items.filter((item) => item.kind === 'file');
				loadError = '';
			} catch (error) {
				loadError = errorMessage(error);
			} finally {
				isLoading = false;
			}
		}, SEARCH_DELAY_MS);
		return () => clearTimeout(timer);
	});

	function pick(file: NodeView) {
		onpick(file);
		query = '';
	}
</script>

<Dialog {open} title="Insert image from ZuluDrive" size="lg" {onclose}>
	<div class="relative mb-4">
		<IconMagnifyingGlass class="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-ink-faint" />
		<input type="search" placeholder="Search images by name" bind:value={query} class="{INPUT_CLASS} h-8 pl-8" aria-label="Search images" />
	</div>

	{#if loadError}
		<div class="h-64"><FormError message={loadError} /></div>
	{:else if isLoading && images.length === 0}
		<div class="grid min-h-64 grid-cols-3 content-start gap-2 sm:grid-cols-4">
			{#each Array.from({ length: SKELETON_TILES }, (_, index) => index) as tile (tile)}
				<Skeleton class="aspect-square w-full rounded-md" />
			{/each}
		</div>
	{:else if images.length === 0}
		<div class="h-64 pt-6">
			<EmptyState icon={IconImages} title="No images found" description="Upload images to your drive to insert them here" />
		</div>
	{:else}
		<div class="grid max-h-[60vh] min-h-64 grid-cols-3 content-start gap-2 overflow-y-auto p-0.5 sm:grid-cols-4">
			{#each images as image (image.id)}
				<button
					type="button"
					class="group flex flex-col overflow-hidden rounded-md border border-line text-left hover:border-accent focus-visible:border-accent focus-visible:outline-none"
					title={image.name}
					onclick={() => pick(image)}
				>
					<span class="relative flex aspect-square items-center justify-center overflow-hidden bg-subtle">
						<Thumbnail file={image} />
					</span>
					<span class="truncate px-2 py-1 text-[11px] text-ink-muted group-hover:text-ink" translate="no">{image.name}</span>
				</button>
			{/each}
		</div>
	{/if}
</Dialog>
