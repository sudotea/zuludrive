<script lang="ts">
	import IconCheck from '~icons/ph/check-bold';
	import { MENU_SEPARATOR, type MenuEntry } from '$lib/files/menu';

	const VIEWPORT_MARGIN = 8;

	type Props = {
		x: number;
		y: number;
		entries: MenuEntry[];
		onclose: () => void;
	};

	let { x, y, entries, onclose }: Props = $props();

	let menuElement: HTMLDivElement | undefined = $state();
	let left = $state(0);
	let top = $state(0);

	$effect(() => {
		left = x;
		top = y;
		if (!menuElement) {
			return;
		}
		const bounds = menuElement.getBoundingClientRect();
		left = Math.max(VIEWPORT_MARGIN, Math.min(x, window.innerWidth - bounds.width - VIEWPORT_MARGIN));
		top = Math.max(VIEWPORT_MARGIN, Math.min(y, window.innerHeight - bounds.height - VIEWPORT_MARGIN));
	});

	function handlePointerDown(event: PointerEvent) {
		if (menuElement && !menuElement.contains(event.target as Node)) {
			onclose();
		}
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') {
			onclose();
		}
	}
</script>

<svelte:window
	onpointerdown={handlePointerDown}
	onkeydown={handleKeydown}
	onblur={onclose}
	onresize={onclose}
/>

<div
	bind:this={menuElement}
	role="menu"
	class="fixed z-50 min-w-44 rounded-md border border-line bg-surface p-1 text-[13px] shadow-menu"
	style="left: {left}px; top: {top}px"
>
	{#each entries as entry, index (index)}
		{#if entry === MENU_SEPARATOR}
			<div class="my-1"></div>
		{:else}
			<button
				type="button"
				role={entry.checked === undefined ? 'menuitem' : 'menuitemradio'}
				aria-checked={entry.checked}
				class="flex w-full items-center gap-2 rounded-sm px-2 py-1.5 text-left disabled:cursor-not-allowed disabled:opacity-40 disabled:hover:bg-transparent sm:py-1 {entry.danger
					? 'text-danger hover:bg-danger-soft'
					: 'text-ink hover:bg-subtle'}"
				disabled={entry.disabled}
				onclick={() => {
					onclose();
					entry.onselect();
				}}
			>
				<entry.icon class="size-4 {entry.danger ? '' : 'text-ink-muted'}" />
				<span class="flex-1">{entry.label}</span>
				{#if entry.checked}
					<IconCheck class="size-3.5 text-accent" />
				{/if}
			</button>
		{/if}
	{/each}
</div>
