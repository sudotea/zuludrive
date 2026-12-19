<script lang="ts">
	import ItemsSkeleton from '$lib/components/files/ItemsSkeleton.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	const navigationRows = [0, 1, 2, 3, 4, 5];
</script>

<div class="flex h-dvh overflow-hidden bg-sidebar" role="status" aria-label="Loading ZuluDrive">
	<aside class="hidden w-52 shrink-0 flex-col md:flex">
		<div class="flex h-12 items-center gap-2 px-4">
			<Skeleton class="h-6 w-14" />
		</div>
		<div class="px-2.5 pb-3">
			<Skeleton class="h-9 w-full rounded-md" />
		</div>
		<div class="flex flex-col gap-1 px-3">
			{#each navigationRows as row (row)}
				<div class="flex h-8 items-center gap-2.5 px-2.5">
					<Skeleton class="size-[18px]" />
					<Skeleton class="h-3 {row % 2 === 0 ? 'w-24' : 'w-16'}" />
				</div>
			{/each}
		</div>
		<div class="mt-auto p-4">
			<Skeleton class="h-20 w-full rounded-md" />
		</div>
	</aside>

	<div class="flex min-w-0 flex-1 flex-col">
		<header class="flex h-12 shrink-0 items-center gap-2 px-3">
			<Skeleton class="size-8 rounded-md" />
			<div class="flex flex-1 justify-center">
				<Skeleton class="h-8 w-full max-w-2xl rounded-md" />
			</div>
			<Skeleton class="size-8 rounded-md" />
			<Skeleton class="size-8 rounded-md" />
		</header>
		<main
			class="min-h-0 flex-1 overflow-hidden border-line bg-canvas md:mr-2 md:mb-2 md:rounded-md md:border"
		>
			<div class="flex items-center gap-3 px-3 pt-4 pb-3 sm:px-6 sm:pt-5">
				<Skeleton class="h-6 w-36" />
				<div class="flex-1"></div>
				<Skeleton class="h-8 w-16 rounded-md" />
			</div>
			<ItemsSkeleton />
		</main>
	</div>
</div>
