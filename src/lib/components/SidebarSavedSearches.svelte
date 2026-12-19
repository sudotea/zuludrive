<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import IconCaret from '~icons/ph/caret-down';
	import IconSearch from '~icons/ph/magnifying-glass';
	import IconX from '~icons/ph/x';
	import { errorMessage } from '$lib/api/client';
	import { savedSearches, searchQueryOf } from '$lib/stores/saved-searches.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';

	const COLLAPSED_STORAGE_KEY = 'zuludrive-sidebar-saved-searches-collapsed';

	let isCollapsed = $state(localStorage.getItem(COLLAPSED_STORAGE_KEY) === 'true');

	const currentQuery = $derived(page.url.pathname === '/search' ? searchQueryOf(page.url.searchParams) : null);

	onMount(() => {
		savedSearches.refresh();
	});

	function toggle() {
		isCollapsed = !isCollapsed;
		localStorage.setItem(COLLAPSED_STORAGE_KEY, String(isCollapsed));
	}

	async function remove(searchId: string) {
		try {
			await savedSearches.remove(searchId);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}
</script>

{#if savedSearches.list.length > 0}
	<section class="mt-4 px-2" aria-label="Saved searches">
		<button
			type="button"
			class="flex h-7 w-full items-center gap-2 rounded-md px-2.5 text-left text-[11px] font-semibold tracking-wide text-ink-faint uppercase hover:text-ink"
			aria-expanded={!isCollapsed}
			onclick={toggle}
		>
			<span class="flex-1">Saved searches</span>
			<IconCaret class="size-3.5 transition-transform {isCollapsed ? '-rotate-90' : ''}" />
		</button>
		{#if !isCollapsed}
			<ul class="mt-0.5 flex max-h-56 flex-col gap-px overflow-y-auto">
				{#each savedSearches.list as search (search.id)}
					{@const isActive = currentQuery === search.query}
					<li class="group relative">
						<a
							href="/search?{search.query}"
							class="flex h-8 items-center gap-2.5 rounded-md pr-7 pl-2.5 {isActive
								? 'bg-accent-soft font-semibold text-ink'
								: 'text-ink-muted hover:bg-subtle hover:text-ink'}"
							aria-current={isActive ? 'page' : undefined}
						>
							<IconSearch class="size-4 shrink-0 {isActive ? 'text-accent' : ''}" />
							<span class="min-w-0 flex-1 truncate">{search.name}</span>
						</a>
						<button
							type="button"
							class="absolute top-1.5 right-1 rounded-sm p-0.5 text-ink-faint opacity-0 group-hover:opacity-100 hover:bg-surface hover:text-ink focus:opacity-100"
							aria-label="Remove saved search {search.name}"
							title="Remove"
							onclick={() => remove(search.id)}
						>
							<IconX class="size-3.5" />
						</button>
					</li>
				{/each}
			</ul>
		{/if}
	</section>
{/if}
