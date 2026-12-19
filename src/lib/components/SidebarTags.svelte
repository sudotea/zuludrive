<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import IconCaret from '~icons/ph/caret-down';
	import { swatch } from '$lib/groups/appearance';
	import { onFolderChanged } from '$lib/stores/file-events';
	import { tags } from '$lib/stores/tags.svelte';

	const COLLAPSED_STORAGE_KEY = 'zuludrive-sidebar-tags-collapsed';

	let isCollapsed = $state(localStorage.getItem(COLLAPSED_STORAGE_KEY) === 'true');

	onMount(() => {
		tags.refresh();
		return onFolderChanged(() => tags.refresh());
	});

	function toggle() {
		isCollapsed = !isCollapsed;
		localStorage.setItem(COLLAPSED_STORAGE_KEY, String(isCollapsed));
	}
</script>

{#if tags.list.length > 0}
	<section class="mt-4 px-2" aria-label="Tags">
		<button
			type="button"
			class="flex h-7 w-full items-center gap-2 rounded-md px-2.5 text-left text-[11px] font-semibold tracking-wide text-ink-faint uppercase hover:text-ink"
			aria-expanded={!isCollapsed}
			onclick={toggle}
		>
			<span class="flex-1">Tags</span>
			<IconCaret class="size-3.5 transition-transform {isCollapsed ? '-rotate-90' : ''}" />
		</button>
		{#if !isCollapsed}
			<ul class="mt-0.5 flex max-h-56 flex-col gap-px overflow-y-auto">
				{#each tags.list as tag (tag.id)}
					{@const isActive = page.url.pathname === `/tags/${tag.id}`}
					<li>
						<a
							href="/tags/{tag.id}"
							class="flex h-8 items-center gap-2.5 rounded-md px-2.5 {isActive
								? 'bg-accent-soft font-semibold text-ink'
								: 'text-ink-muted hover:bg-subtle hover:text-ink'}"
							aria-current={isActive ? 'page' : undefined}
						>
							<span class="size-2.5 shrink-0 rounded-full" style="background-color: {swatch(tag.color)}"></span>
							<span class="min-w-0 flex-1 truncate">{tag.name}</span>
							<span class="font-mono text-[10px] text-ink-faint">{tag.item_count}</span>
						</a>
					</li>
				{/each}
			</ul>
		{/if}
	</section>
{/if}
