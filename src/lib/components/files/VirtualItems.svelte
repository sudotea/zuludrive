<script lang="ts" generics="Item extends { id: string }">
	import type { Snippet } from 'svelte';
	import type { ScrollViewport } from '$lib/files/scroll-viewport.svelte';
	import {
		VIRTUALIZE_FROM_ITEMS,
		indexesInBox,
		itemTop,
		rowWindow,
		scrollRangeIntoView,
		type Box,
		type GridGeometry
	} from '$lib/files/virtual-list';

	type Measurements = Omit<GridGeometry, 'itemCount' | 'top' | 'left'>;

	type Props = {
		items: Item[];
		viewport: ScrollViewport;
		class?: string;
		topInset?: number;
		row: Snippet<[Item, number]>;
	};

	let { items, viewport, class: className = '', topInset = 0, row }: Props = $props();

	const ESTIMATED_ROW_HEIGHT = 32;

	let listElement = $state<HTMLDivElement>();
	let measured = $state<Measurements>({
		columns: 1,
		rowPitch: ESTIMATED_ROW_HEIGHT,
		itemHeight: ESTIMATED_ROW_HEIGHT,
		columnPitch: 0,
		itemWidth: 0
	});

	const isVirtual = $derived(items.length >= VIRTUALIZE_FROM_ITEMS);

	function geometry(): GridGeometry | null {
		if (!listElement) {
			return null;
		}
		return { itemCount: items.length, ...measured, top: listElement.offsetTop, left: listElement.offsetLeft };
	}

	const range = $derived.by(() => {
		const current = isVirtual ? geometry() : null;
		if (!current) {
			return { start: 0, end: items.length, paddingTop: 0, paddingBottom: 0 };
		}
		return rowWindow(current, viewport.scrollTop, viewport.height || window.innerHeight);
	});

	function sameMeasurements(next: Measurements): boolean {
		return (
			next.columns === measured.columns &&
			next.rowPitch === measured.rowPitch &&
			next.itemHeight === measured.itemHeight &&
			next.columnPitch === measured.columnPitch &&
			next.itemWidth === measured.itemWidth
		);
	}

	function measure() {
		const first = listElement?.querySelector<HTMLElement>(':scope > *');
		if (!listElement || !first || first.offsetHeight === 0) {
			return;
		}
		const style = getComputedStyle(listElement);
		const isGrid = style.display === 'grid';
		const columns = isGrid ? Math.max(1, style.gridTemplateColumns.split(' ').filter(Boolean).length) : 1;
		const rowGap = isGrid ? parseFloat(style.rowGap) || 0 : 0;
		const columnGap = isGrid ? parseFloat(style.columnGap) || 0 : 0;
		const itemWidth = isGrid ? first.offsetWidth : listElement.clientWidth;
		const next: Measurements = {
			columns,
			rowPitch: first.offsetHeight + rowGap,
			itemHeight: first.offsetHeight,
			columnPitch: itemWidth + columnGap,
			itemWidth
		};
		if (!sameMeasurements(next)) {
			measured = next;
		}
	}

	$effect(() => {
		void items.length;
		void viewport.width;
		measure();
	});

	export function idsInBox(box: Box): string[] {
		const current = isVirtual ? geometry() : null;
		if (!current) {
			return [];
		}
		return indexesInBox(current, box).map((index) => items[index].id);
	}

	export function scrollToIndex(index: number) {
		const current = geometry();
		if (current && viewport.element) {
			scrollRangeIntoView(viewport.element, itemTop(current, index), current.itemHeight, topInset);
		}
	}
</script>

<div
	bind:this={listElement}
	class={className}
	style={isVirtual ? `padding-top: ${range.paddingTop}px; padding-bottom: ${range.paddingBottom}px` : undefined}
>
	{#each items.slice(range.start, range.end) as entry, offset (entry.id)}
		{@render row(entry, range.start + offset)}
	{/each}
</div>
