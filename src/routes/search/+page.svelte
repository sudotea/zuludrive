<script lang="ts">
	import { page } from '$app/state';
	import IconBookmark from '~icons/ph/bookmark-simple';
	import IconBookmarkFill from '~icons/ph/bookmark-simple-fill';
	import IconSearch from '~icons/ph/magnifying-glass-duotone';
	import IconSliders from '~icons/ph/sliders-horizontal';
	import { searchNodes } from '$lib/api/nodes';
	import AdvancedSearchDialog from '$lib/components/files/AdvancedSearchDialog.svelte';
	import CollectionView from '$lib/components/files/CollectionView.svelte';
	import NameDialog from '$lib/components/files/NameDialog.svelte';
	import SearchFilterChips from '$lib/components/files/SearchFilterChips.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import { SEARCH_FILTERS, SEARCH_SYNTAX_HINTS } from '$lib/files/search-filters';
	import { savedSearches, searchQueryOf } from '$lib/stores/saved-searches.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';

	const RESULT_LIMIT = '200';
	const EXTRA_FILTER_KEYS = ['ext', 'created', 'in', 'tag', 'sort'];

	let snippets = $state<Record<string, string>>({});
	let isAdvancedOpen = $state(false);
	let isSaveOpen = $state(false);

	const query = $derived(page.url.searchParams.get('q') ?? '');
	const hasFilters = $derived(
		SEARCH_FILTERS.some((filter) => page.url.searchParams.has(filter.key)) ||
			EXTRA_FILTER_KEYS.some((key) => page.url.searchParams.has(key))
	);
	const searchKey = $derived(page.url.search);
	const savedQuery = $derived(searchQueryOf(page.url.searchParams));
	const existingSaved = $derived(savedSearches.findByQuery(savedQuery));
	const loadResults = $derived.by(() => {
		const params = new URLSearchParams(page.url.searchParams);
		params.set('limit', RESULT_LIMIT);
		return async () => {
			const results = await searchNodes(params);
			snippets = results.snippets;
			return results.items;
		};
	});

	async function saveSearch(name: string) {
		await savedSearches.save(name, savedQuery);
		toasts.show('Search saved to the sidebar');
	}

	async function forgetSearch() {
		if (existingSaved) {
			await savedSearches.remove(existingSaved.id);
			toasts.show('Saved search removed');
		}
	}
</script>

<PageHead title={query ? `Search: ${query}` : 'Search'} description="Search your drive" />

{#key searchKey}
	<CollectionView
		title={query ? `Results for "${query}"` : hasFilters ? 'Filtered results' : 'Search'}
		description="Names and text inside files in your drive, and shared items when the owner filter says anyone"
		emptyIcon={IconSearch}
		emptyTitle={query || hasFilters ? 'No matches' : 'Search your drive'}
		emptyDescription={query || hasFilters ? 'Try fewer words or remove a filter' : 'Type in the search bar or pick a filter above'}
		canEdit={true}
		load={loadResults}
		{snippets}
	>
		{#snippet headerControls()}
			<Button variant="ghost" onclick={() => (isAdvancedOpen = true)}>
				<IconSliders class="size-4" />
				<span class="hidden sm:inline">Advanced</span>
			</Button>
			{#if query || hasFilters}
				{#if existingSaved}
					<Button variant="ghost" onclick={forgetSearch} title="Remove from saved searches">
						<IconBookmarkFill class="size-4 text-accent" />
						<span class="hidden sm:inline">Saved</span>
					</Button>
				{:else}
					<Button variant="ghost" onclick={() => (isSaveOpen = true)}>
						<IconBookmark class="size-4" />
						<span class="hidden sm:inline">Save search</span>
					</Button>
				{/if}
			{/if}
		{/snippet}
		{#snippet subheader()}
			<div>
				<SearchFilterChips />
				{#if !query && !hasFilters}
					<dl class="mt-4 grid max-w-3xl grid-cols-1 gap-x-6 gap-y-1.5 text-xs sm:grid-cols-2">
						{#each SEARCH_SYNTAX_HINTS as hint (hint.example)}
							<div class="flex gap-2">
								<dt class="shrink-0 font-mono text-accent">{hint.example}</dt>
								<dd class="truncate text-ink-faint">{hint.meaning}</dd>
							</div>
						{/each}
					</dl>
				{/if}
			</div>
		{/snippet}
	</CollectionView>
{/key}

<AdvancedSearchDialog open={isAdvancedOpen} current={page.url.searchParams} onclose={() => (isAdvancedOpen = false)} />

<NameDialog
	open={isSaveOpen}
	title="Save search"
	submitLabel="Save"
	initialValue={query || 'My search'}
	onsubmit={saveSearch}
	onclose={() => (isSaveOpen = false)}
/>
