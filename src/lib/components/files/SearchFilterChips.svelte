<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import IconCaret from '~icons/ph/caret-down';
	import IconSort from '~icons/ph/sort-ascending';
	import IconX from '~icons/ph/x';
	import { SEARCH_FILTERS, SORT_OPTIONS, type FilterDefinition } from '$lib/files/search-filters';

	let openKey = $state<string | null>(null);
	let container: HTMLDivElement | undefined = $state();

	const params = $derived(page.url.searchParams);
	const activeSort = $derived(params.get('sort') ?? 'relevance');
	const hasFilters = $derived(SEARCH_FILTERS.some((filter) => params.has(filter.key)) || params.has('sort'));

	function update(changes: Record<string, string | null>) {
		const next = new URLSearchParams(page.url.searchParams);
		for (const [key, value] of Object.entries(changes)) {
			if (value === null) next.delete(key);
			else next.set(key, value);
		}
		openKey = null;
		goto(`/search?${next}`, { replaceState: true, keepFocus: true, noScroll: true });
	}

	function chipLabel(filter: FilterDefinition): string {
		const value = params.get(filter.key);
		return filter.options.find((option) => option.value === value)?.label ?? filter.label;
	}

	function chipClass(isActive: boolean): string {
		return `flex h-7 items-center gap-1.5 rounded-md border px-2.5 text-[12px] ${
			isActive ? 'border-transparent bg-accent-soft font-medium text-accent' : 'border-line bg-surface text-ink-muted hover:bg-subtle hover:text-ink'
		}`;
	}

	function handleWindowClick(event: MouseEvent) {
		if (openKey && container && !container.contains(event.target as Node)) openKey = null;
	}
</script>

<svelte:window onclick={handleWindowClick} />

<div class="flex flex-wrap items-center gap-1.5" bind:this={container}>
	{#each SEARCH_FILTERS as filter (filter.key)}
		{@const isActive = params.has(filter.key)}
		<div class="relative">
			<button
				type="button"
				class={chipClass(isActive)}
				aria-haspopup="listbox"
				aria-expanded={openKey === filter.key}
				onclick={() => (openKey = openKey === filter.key ? null : filter.key)}
			>
				{chipLabel(filter)}
				<IconCaret class="size-3" />
			</button>
			{#if openKey === filter.key}
				<ul class="absolute top-full left-0 z-30 mt-1 min-w-44 rounded-md border border-line bg-surface p-1 shadow-menu" role="listbox">
					{#each filter.options as option (option.value)}
						<li>
							<button
								type="button"
								role="option"
								aria-selected={params.get(filter.key) === option.value}
								class="w-full rounded-sm px-2.5 py-1.5 text-left text-[13px] hover:bg-subtle {params.get(filter.key) === option.value
									? 'font-medium text-accent'
									: ''}"
								onclick={() => update({ [filter.key]: option.value })}
							>
								{option.label}
							</button>
						</li>
					{/each}
					{#if isActive}
						<li>
							<button
								type="button"
								class="w-full rounded-sm px-2.5 py-1.5 text-left text-[13px] text-ink-faint hover:bg-subtle"
								onclick={() => update({ [filter.key]: null })}
							>
								Any
							</button>
						</li>
					{/if}
				</ul>
			{/if}
		</div>
	{/each}

	<div class="relative ml-auto">
		<button
			type="button"
			class={chipClass(activeSort !== 'relevance')}
			aria-haspopup="listbox"
			aria-expanded={openKey === 'sort'}
			onclick={() => (openKey = openKey === 'sort' ? null : 'sort')}
		>
			<IconSort class="size-3.5" />
			{SORT_OPTIONS.find((option) => option.value === activeSort)?.label ?? 'Best match'}
		</button>
		{#if openKey === 'sort'}
			<ul class="absolute top-full right-0 z-30 mt-1 min-w-40 rounded-md border border-line bg-surface p-1 shadow-menu" role="listbox">
				{#each SORT_OPTIONS as option (option.value)}
					<li>
						<button
							type="button"
							role="option"
							aria-selected={activeSort === option.value}
							class="w-full rounded-sm px-2.5 py-1.5 text-left text-[13px] hover:bg-subtle {activeSort === option.value
								? 'font-medium text-accent'
								: ''}"
							onclick={() => update({ sort: option.value === 'relevance' ? null : option.value, order: null })}
						>
							{option.label}
						</button>
					</li>
				{/each}
				{#if activeSort !== 'relevance'}
					<li class="my-1"></li>
					<li>
						<button
							type="button"
							class="w-full rounded-sm px-2.5 py-1.5 text-left text-[13px] hover:bg-subtle"
							onclick={() => update({ order: params.get('order') === 'asc' ? 'desc' : 'asc' })}
						>
							{params.get('order') === 'asc' ? 'Switch to descending' : 'Switch to ascending'}
						</button>
					</li>
				{/if}
			</ul>
		{/if}
	</div>

	{#if hasFilters}
		<button
			type="button"
			class="flex h-7 items-center gap-1 rounded-md px-2 text-[12px] text-ink-faint hover:bg-subtle hover:text-ink"
			onclick={() => update(Object.fromEntries([...SEARCH_FILTERS.map((filter) => [filter.key, null]), ['sort', null], ['order', null]]))}
		>
			<IconX class="size-3.5" />
			Clear
		</button>
	{/if}
</div>
