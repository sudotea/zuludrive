<script lang="ts">
	import IconArrowDown from '~icons/ph/arrow-down';
	import IconArrowUp from '~icons/ph/arrow-up';
	import { MENU_SEPARATOR, type MenuEntry } from '$lib/files/menu';
	import { SORT_DIRECTION_OPTIONS, SORT_FIELD_OPTIONS, sortFieldLabel } from '$lib/files/sort-options';
	import { sorting } from '$lib/stores/sorting.svelte';
	import ContextMenu from '$lib/components/ui/ContextMenu.svelte';

	type MenuPosition = { x: number; y: number };

	let menuPosition = $state<MenuPosition | null>(null);

	const fieldLabel = $derived(sortFieldLabel(sorting.field));

	const entries = $derived<MenuEntry[]>([
		...SORT_FIELD_OPTIONS.map((option) => ({
			label: option.label,
			icon: option.icon,
			checked: sorting.field === option.value,
			onselect: () => sorting.chooseField(option.value)
		})),
		MENU_SEPARATOR,
		...SORT_DIRECTION_OPTIONS.map((option) => ({
			label: option.label,
			icon: option.icon,
			checked: sorting.direction === option.value,
			onselect: () => sorting.chooseDirection(option.value)
		}))
	]);

	function toggleMenu(event: MouseEvent) {
		if (menuPosition) {
			menuPosition = null;
			return;
		}
		const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
		menuPosition = { x: bounds.left, y: bounds.bottom + 4 };
	}
</script>

<button
	type="button"
	class="flex h-7 shrink-0 items-center gap-1 rounded-md border border-line px-2 text-[12px] text-ink-muted hover:bg-subtle hover:text-ink"
	aria-label="Sort by {fieldLabel}, {sorting.direction}"
	aria-haspopup="menu"
	aria-expanded={menuPosition !== null}
	title="Sort"
	onpointerdown={(event) => event.stopPropagation()}
	onclick={toggleMenu}
>
	{#if sorting.direction === 'ascending'}
		<IconArrowUp class="size-3.5" />
	{:else}
		<IconArrowDown class="size-3.5" />
	{/if}
	<span class="hidden md:inline">{fieldLabel}</span>
</button>

{#if menuPosition}
	<ContextMenu x={menuPosition.x} y={menuPosition.y} {entries} onclose={() => (menuPosition = null)} />
{/if}
