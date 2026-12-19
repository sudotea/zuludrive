<script lang="ts">
	import IconGridLarge from '~icons/ph/squares-four';
	import IconGridMedium from '~icons/ph/grid-four';
	import IconGridSmall from '~icons/ph/grid-nine';
	import IconList from '~icons/ph/list-bullets';
	import IconStar from '~icons/ph/star';
	import IconStarFilled from '~icons/ph/star-fill';
	import type { PhotoKind } from '$lib/api/nodes';
	import { photoView, type PhotoLayout } from '$lib/stores/photo-view.svelte';

	const KINDS: [PhotoKind, string][] = [
		['all', 'All'],
		['photos', 'Photos'],
		['videos', 'Videos']
	];

	const LAYOUTS: { value: PhotoLayout; label: string; icon: typeof IconList }[] = [
		{ value: 'small', label: 'Small tiles', icon: IconGridSmall },
		{ value: 'medium', label: 'Medium tiles', icon: IconGridMedium },
		{ value: 'large', label: 'Large tiles', icon: IconGridLarge },
		{ value: 'list', label: 'List', icon: IconList }
	];

	const segmentClass = (isActive: boolean) =>
		`rounded-sm px-2.5 py-1 text-[12px] ${isActive ? 'bg-surface font-medium text-ink shadow-[0_1px_2px_rgb(0_0_0/0.08)]' : 'text-ink-muted hover:text-ink'}`;
	const iconSegmentClass = (isActive: boolean) =>
		`flex items-center rounded-sm p-1 ${isActive ? 'bg-surface text-ink shadow-[0_1px_2px_rgb(0_0_0/0.08)]' : 'text-ink-muted hover:text-ink'}`;
</script>

<div class="flex flex-wrap items-center gap-2 px-3 pb-2 sm:px-4">
	<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Show">
		{#each KINDS as [value, label] (value)}
			<button
				type="button"
				role="radio"
				aria-checked={photoView.kind === value}
				class={segmentClass(photoView.kind === value)}
				onclick={() => photoView.setKind(value)}
			>
				{label}
			</button>
		{/each}
	</div>
	<button
		type="button"
		aria-pressed={photoView.starredOnly}
		class="flex items-center gap-1.5 rounded-md border px-2.5 py-1 text-[12px] {photoView.starredOnly
			? 'border-accent bg-accent-soft text-accent'
			: 'border-line text-ink-muted hover:bg-subtle hover:text-ink'}"
		onclick={() => photoView.toggleStarred()}
	>
		{#if photoView.starredOnly}
			<IconStarFilled class="size-3.5" />
		{:else}
			<IconStar class="size-3.5" />
		{/if}
		Starred
	</button>
	<div class="ml-auto flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="View">
		{#each LAYOUTS as layout (layout.value)}
			<button
				type="button"
				role="radio"
				aria-checked={photoView.layout === layout.value}
				aria-label={layout.label}
				title={layout.label}
				class={iconSegmentClass(photoView.layout === layout.value)}
				onclick={() => photoView.setLayout(layout.value)}
			>
				<layout.icon class="size-4" />
			</button>
		{/each}
	</div>
</div>
