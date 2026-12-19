<script lang="ts">
	import IconCaret from '~icons/ph/caret-down';
	import { ADMIN_NAV_GROUPS, TOP_LEVEL_TAB_IDS, adminTab, adminTabHref, type AdminTabId } from './admin-tabs';

	let { activeTabId }: { activeTabId: AdminTabId } = $props();

	const COLLAPSED_STORAGE_KEY = 'zuludrive-admin-collapsed-groups';

	function readCollapsed(): string[] {
		try {
			return JSON.parse(localStorage.getItem(COLLAPSED_STORAGE_KEY) ?? '[]');
		} catch {
			return [];
		}
	}

	let collapsedGroupIds = $state<string[]>(readCollapsed());

	function isOpen(groupId: string, tabIds: AdminTabId[]): boolean {
		return tabIds.includes(activeTabId) || !collapsedGroupIds.includes(groupId);
	}

	function toggleGroup(groupId: string, tabIds: AdminTabId[]) {
		collapsedGroupIds = isOpen(groupId, tabIds)
			? [...collapsedGroupIds, groupId]
			: collapsedGroupIds.filter((id) => id !== groupId);
		try {
			localStorage.setItem(COLLAPSED_STORAGE_KEY, JSON.stringify(collapsedGroupIds));
		} catch {
			return;
		}
	}

	function linkClass(isActive: boolean): string {
		return isActive ? 'bg-accent-soft font-semibold text-ink' : 'text-ink-muted hover:bg-subtle hover:text-ink';
	}
</script>

{#snippet tabLink(tabId: AdminTabId, isNested: boolean)}
	{@const tab = adminTab(tabId)}
	{@const isActive = activeTabId === tabId}
	<a
		href={adminTabHref(tabId)}
		class="flex h-8 shrink-0 items-center gap-2.5 rounded-md px-2.5 md:h-9 {isNested ? 'md:pl-8' : ''} {linkClass(isActive)}"
		aria-current={isActive ? 'page' : undefined}
	>
		<tab.icon class="size-4 shrink-0 {isActive ? 'text-accent' : ''}" />
		{tab.label}
	</a>
{/snippet}

<nav class="flex gap-0.5 overflow-x-auto px-2 pb-2 md:flex-col md:overflow-visible md:px-3 md:pt-1 md:pb-0" aria-label="Admin sections">
	{#each TOP_LEVEL_TAB_IDS as tabId (tabId)}
		{@render tabLink(tabId, false)}
	{/each}

	{#each ADMIN_NAV_GROUPS as group (group.id)}
		{@const groupIsOpen = isOpen(group.id, group.tabIds)}
		<button
			type="button"
			class="hidden h-9 items-center gap-2.5 rounded-md px-2.5 text-left text-[11px] font-semibold tracking-wide text-ink-faint uppercase hover:bg-subtle hover:text-ink md:mt-3 md:flex"
			aria-expanded={groupIsOpen}
			onclick={() => toggleGroup(group.id, group.tabIds)}
		>
			<group.icon class="size-4 shrink-0" />
			<span class="flex-1">{group.label}</span>
			<IconCaret class="size-3.5 transition-transform {groupIsOpen ? 'rotate-180' : ''}" />
		</button>
		{#each group.tabIds as tabId (tabId)}
			<div class="contents {groupIsOpen ? '' : 'md:hidden'}">
				{@render tabLink(tabId, true)}
			</div>
		{/each}
	{/each}
</nav>
