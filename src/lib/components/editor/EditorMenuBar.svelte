<script lang="ts">
	import type { EditorMenu } from '$lib/files/editor-menus';
	import type { MenuEntry } from '$lib/files/menu';
	import ContextMenu from '$lib/components/ui/ContextMenu.svelte';

	let { menus }: { menus: () => EditorMenu[] } = $props();

	const MENU_GAP_PX = 2;

	let openMenu = $state<{ label: string; x: number; y: number; entries: MenuEntry[] } | null>(null);

	function show(label: string, button: HTMLElement) {
		const menu = menus().find((candidate) => candidate.label === label);
		if (!menu) return;
		const bounds = button.getBoundingClientRect();
		openMenu = { label, x: bounds.left, y: bounds.bottom + MENU_GAP_PX, entries: menu.entries };
	}

	function toggle(label: string, button: HTMLElement) {
		if (openMenu?.label === label) {
			openMenu = null;
		} else {
			show(label, button);
		}
	}

	function switchTo(label: string, button: HTMLElement) {
		if (openMenu && openMenu.label !== label) {
			show(label, button);
		}
	}
</script>

<nav class="-ml-1.5 flex items-center" aria-label="Editor menu">
	{#each menus() as menu (menu.label)}
		<button
			type="button"
			aria-haspopup="menu"
			aria-expanded={openMenu?.label === menu.label}
			class="rounded-sm px-1.5 py-0.5 text-[12px] {openMenu?.label === menu.label
				? 'bg-subtle text-ink'
				: 'text-ink-muted hover:bg-subtle hover:text-ink'}"
			onpointerdown={(event) => event.stopPropagation()}
			onclick={(event) => toggle(menu.label, event.currentTarget)}
			onpointerenter={(event) => switchTo(menu.label, event.currentTarget)}
		>
			{menu.label}
		</button>
	{/each}
</nav>

{#if openMenu}
	<ContextMenu x={openMenu.x} y={openMenu.y} entries={openMenu.entries} onclose={() => (openMenu = null)} />
{/if}
