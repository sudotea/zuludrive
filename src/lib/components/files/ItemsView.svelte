<script lang="ts">
	import { onDestroy, type Snippet } from 'svelte';
	import type { NodeView } from '$lib/api/nodes';
	import type { ItemInteractions } from '$lib/files/item-interactions';
	import { ScrollViewport } from '$lib/files/scroll-viewport.svelte';
	import type { Selection } from '$lib/files/selection.svelte';
	import type { Box } from '$lib/files/virtual-list';
	import { layout } from '$lib/stores/layout.svelte';
	import FileGrid from './FileGrid.svelte';
	import FileTable from './FileTable.svelte';

	const DRAG_THRESHOLD_PX = 4;
	const EDGE_ZONE_PX = 40;
	const MAX_SCROLL_STEP_PX = 18;
	const ITEM_SELECTOR = '[data-node-id]';
	const ARROW_KEYS = new Set(['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight']);

	type Props = {
		items: NodeView[];
		selection: Selection;
		interactions: ItemInteractions;
		snippets?: Record<string, string>;
		onkeydown?: (event: KeyboardEvent) => void;
		onbackgroundcontextmenu?: (event: MouseEvent) => void;
		header?: Snippet;
	};

	type DragState = {
		pointerId: number;
		startX: number;
		startY: number;
		lastClientX: number;
		lastClientY: number;
		baseIds: Set<string>;
		isActive: boolean;
	};

	let { items, selection, interactions, snippets, onkeydown, onbackgroundcontextmenu, header }: Props = $props();

	let container: HTMLDivElement | undefined = $state();
	let listView: { idsInBox: (box: Box) => string[]; scrollToIndex: (index: number) => void } | undefined = $state();
	const viewport = new ScrollViewport();
	let marquee = $state<Box | null>(null);
	let dragState: DragState | null = null;
	let autoScrollFrame: number | null = null;
	let suppressNextClick = false;

	function isBackground(event: MouseEvent): boolean {
		const target = event.target as HTMLElement;
		return !target.closest('[role="option"], button, a, input, select');
	}

	function contentPoint(clientX: number, clientY: number): { x: number; y: number } {
		if (!container) {
			return { x: clientX, y: clientY };
		}
		const bounds = container.getBoundingClientRect();
		return {
			x: clientX - bounds.left + container.scrollLeft,
			y: clientY - bounds.top + container.scrollTop
		};
	}

	function intersects(box: Box, element: HTMLElement, containerBounds: DOMRect): boolean {
		if (!container) {
			return false;
		}
		const bounds = element.getBoundingClientRect();
		const left = bounds.left - containerBounds.left + container.scrollLeft;
		const top = bounds.top - containerBounds.top + container.scrollTop;
		return (
			left < box.left + box.width &&
			left + bounds.width > box.left &&
			top < box.top + box.height &&
			top + bounds.height > box.top
		);
	}

	function updateMarquee() {
		if (!dragState || !container) {
			return;
		}
		const current = contentPoint(dragState.lastClientX, dragState.lastClientY);
		const box: Box = {
			left: Math.min(dragState.startX, current.x),
			top: Math.min(dragState.startY, current.y),
			width: Math.abs(current.x - dragState.startX),
			height: Math.abs(current.y - dragState.startY)
		};

		if (!dragState.isActive) {
			if (box.width < DRAG_THRESHOLD_PX && box.height < DRAG_THRESHOLD_PX) {
				return;
			}
			dragState.isActive = true;
			container.focus();
		}

		marquee = box;
		const containerBounds = container.getBoundingClientRect();
		const hitIds = new Set(listView?.idsInBox(box) ?? []);
		for (const element of container.querySelectorAll<HTMLElement>(ITEM_SELECTOR)) {
			const nodeId = element.dataset.nodeId;
			if (nodeId && intersects(box, element, containerBounds)) {
				hitIds.add(nodeId);
			}
		}
		selection.replaceWith([...dragState.baseIds, ...hitIds]);
	}

	function autoScrollStep() {
		if (!dragState?.isActive || !container) {
			autoScrollFrame = null;
			return;
		}
		const bounds = container.getBoundingClientRect();
		const pointerY = dragState.lastClientY;
		let step = 0;
		if (pointerY < bounds.top + EDGE_ZONE_PX) {
			step = -Math.ceil(((bounds.top + EDGE_ZONE_PX - pointerY) / EDGE_ZONE_PX) * MAX_SCROLL_STEP_PX);
		} else if (pointerY > bounds.bottom - EDGE_ZONE_PX) {
			step = Math.ceil(((pointerY - (bounds.bottom - EDGE_ZONE_PX)) / EDGE_ZONE_PX) * MAX_SCROLL_STEP_PX);
		}
		if (step !== 0) {
			container.scrollTop += step;
			updateMarquee();
		}
		autoScrollFrame = requestAnimationFrame(autoScrollStep);
	}

	function stopAutoScroll() {
		if (autoScrollFrame !== null) {
			cancelAnimationFrame(autoScrollFrame);
			autoScrollFrame = null;
		}
	}

	function handlePointerDown(event: PointerEvent) {
		if (event.button !== 0 || event.pointerType === 'touch' || !isBackground(event) || !container) {
			return;
		}
		const start = contentPoint(event.clientX, event.clientY);
		const keepsSelection = event.ctrlKey || event.metaKey || event.shiftKey;
		dragState = {
			pointerId: event.pointerId,
			startX: start.x,
			startY: start.y,
			lastClientX: event.clientX,
			lastClientY: event.clientY,
			baseIds: keepsSelection ? new Set(selection.ids) : new Set(),
			isActive: false
		};
		container.setPointerCapture(event.pointerId);
	}

	function handlePointerMove(event: PointerEvent) {
		if (!dragState || event.pointerId !== dragState.pointerId) {
			return;
		}
		dragState.lastClientX = event.clientX;
		dragState.lastClientY = event.clientY;
		updateMarquee();
		if (dragState.isActive && autoScrollFrame === null) {
			autoScrollFrame = requestAnimationFrame(autoScrollStep);
		}
	}

	function handlePointerUp(event: PointerEvent) {
		if (!dragState || event.pointerId !== dragState.pointerId) {
			return;
		}
		suppressNextClick = dragState.isActive;
		dragState = null;
		marquee = null;
		stopAutoScroll();
		if (container?.hasPointerCapture(event.pointerId)) {
			container.releasePointerCapture(event.pointerId);
		}
	}

	function handleClick(event: MouseEvent) {
		if (suppressNextClick) {
			suppressNextClick = false;
			return;
		}
		if (isBackground(event)) {
			selection.clear();
		}
	}

	function handleContextMenu(event: MouseEvent) {
		if (isBackground(event) && onbackgroundcontextmenu) {
			onbackgroundcontextmenu(event);
		}
	}

	function revealIndex(index: number | null) {
		if (index === null || !container || !items[index]) {
			return;
		}
		const element = container.querySelector<HTMLElement>(`[data-node-id="${CSS.escape(items[index].id)}"]`);
		if (element) {
			element.scrollIntoView({ block: 'nearest' });
		} else {
			listView?.scrollToIndex(index);
		}
	}

	function handleKeydown(event: KeyboardEvent) {
		onkeydown?.(event);
		if (ARROW_KEYS.has(event.key)) {
			revealIndex(selection.anchor);
		}
	}

	$effect(() => {
		if (container) {
			return viewport.attach(container);
		}
	});

	onDestroy(stopAutoScroll);
</script>

<div
	bind:this={container}
	role="listbox"
	aria-multiselectable="true"
	aria-label="Files and folders"
	tabindex="0"
	class="relative h-full overflow-y-auto px-2 pt-0.5 pb-24 outline-none select-none sm:px-3"
	onkeydown={handleKeydown}
	onclick={handleClick}
	oncontextmenu={handleContextMenu}
	onpointerdown={handlePointerDown}
	onpointermove={handlePointerMove}
	onpointerup={handlePointerUp}
	onpointercancel={handlePointerUp}
>
	{@render header?.()}
	{#if layout.viewMode === 'grid'}
		<FileGrid bind:this={listView} {items} {selection} {interactions} {viewport} />
	{:else}
		<FileTable bind:this={listView} {items} {selection} {interactions} {viewport} {snippets} />
	{/if}

	{#if marquee}
		<div
			class="pointer-events-none absolute z-20 rounded-sm border border-accent bg-accent/10"
			style="left: {marquee.left}px; top: {marquee.top}px; width: {marquee.width}px; height: {marquee.height}px"
			aria-hidden="true"
		></div>
	{/if}
</div>
