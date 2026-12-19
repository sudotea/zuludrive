<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import IconSearch from '~icons/ph/magnifying-glass';
	import IconX from '~icons/ph/x';
	import { searchNodes, type NodeView } from '$lib/api/nodes';
	import { openItem } from '$lib/files/item-actions';
	import { forgetRecentSearches, readRecentSearches, rememberSearch, type FilterOption } from '$lib/files/search-filters';
	import {
		SEARCH_OPTIONS,
		buildSearchText,
		findSearchOption,
		parseSearchText,
		type SearchChip,
		type SearchOption
	} from '$lib/files/search-options';
	import { tags } from '$lib/stores/tags.svelte';
	import SearchChipPill from './search/SearchChipPill.svelte';
	import SearchDropdown, { type Suggestion } from './search/SearchDropdown.svelte';

	const SUGGESTION_DELAY_MS = 200;
	const SUGGESTION_LIMIT = '6';
	const COMPLETED_CHIP_PATTERN = /(?:^|\s)(\w+):([^\s"]\S*)\s$/;
	const STARTED_CHIP_PATTERN = /(?:^|\s)(\w+):$/;

	let chips = $state<SearchChip[]>([]);
	let words = $state('');
	let pendingKey = $state<string | null>(null);
	let pendingValue = $state('');
	let wordsInput: HTMLInputElement | undefined = $state();
	let valueInput: HTMLInputElement | undefined = $state();
	let isOpen = $state(false);
	let items = $state<NodeView[]>([]);
	let recent = $state<string[]>([]);
	let highlighted = $state(-1);
	let suggestionTimer: ReturnType<typeof setTimeout> | undefined;
	let requestNumber = 0;

	const pendingOption = $derived(pendingKey ? (findSearchOption(pendingKey) ?? null) : null);
	const lastWord = $derived(words.split(/\s+/).pop() ?? '');
	const pendingChips = $derived(pendingKey && pendingValue.trim() ? [{ key: pendingKey, value: pendingValue.trim() }] : []);
	const searchText = $derived(buildSearchText([...chips, ...pendingChips], words));
	const hasContent = $derived(chips.length > 0 || words.length > 0 || pendingKey !== null);
	const hint = $derived(pendingOption ? (pendingOption.hint ?? pendingOption.description) : undefined);

	function valuesFor(option: SearchOption): FilterOption[] {
		return option.key === 'tag' ? tags.list.map((tag) => ({ value: tag.name, label: tag.name })) : option.values;
	}

	function valueSuggestions(option: SearchOption): Suggestion[] {
		const typed = pendingValue.trim();
		const lowered = typed.toLowerCase();
		const matching = valuesFor(option).filter(
			(value) => !lowered || value.value.toLowerCase().includes(lowered) || value.label.toLowerCase().includes(lowered)
		);
		const custom: Suggestion[] =
			typed && !matching.some((value) => value.value === typed) ? [{ kind: 'value', value: typed, label: `Use "${typed}"` }] : [];
		return [...custom, ...matching.map((value): Suggestion => ({ kind: 'value', value: value.value, label: value.label }))];
	}

	const suggestions = $derived.by<Suggestion[]>(() => {
		if (pendingOption) return valueSuggestions(pendingOption);
		const word = lastWord.toLowerCase();
		const options: Suggestion[] = word.includes(':')
			? []
			: SEARCH_OPTIONS.filter((option) => option.key.startsWith(word)).map((option) => ({ kind: 'option', option }));
		if (!searchText) {
			return [...recent.map((text): Suggestion => ({ kind: 'recent', text })), ...options];
		}
		return [{ kind: 'search', text: searchText }, ...options, ...items.map((item): Suggestion => ({ kind: 'item', item }))];
	});

	$effect(() => {
		const query = page.url.pathname === '/search' ? (page.url.searchParams.get('q') ?? '') : null;
		if (query === null || untrack(() => isOpen)) return;
		const parsed = parseSearchText(query);
		chips = parsed.chips;
		words = parsed.words;
	});

	$effect(() => {
		const text = searchText;
		clearTimeout(suggestionTimer);
		if (!text || !isOpen || pendingKey) {
			items = [];
			return;
		}
		const currentRequest = ++requestNumber;
		suggestionTimer = setTimeout(async () => {
			try {
				const results = await searchNodes({ q: text, limit: SUGGESTION_LIMIT });
				if (currentRequest === requestNumber) items = results.items;
			} catch {
				items = [];
			}
		}, SUGGESTION_DELAY_MS);
	});

	function open() {
		recent = readRecentSearches();
		isOpen = true;
	}

	function close() {
		isOpen = false;
		highlighted = -1;
	}

	async function focusWords() {
		await tick();
		wordsInput?.focus();
	}

	async function startChip(key: string, value = '') {
		pendingKey = key;
		pendingValue = value;
		highlighted = -1;
		open();
		await tick();
		valueInput?.focus();
	}

	function finishChip(value = pendingValue) {
		const trimmedValue = value.trim();
		if (pendingKey && trimmedValue) {
			chips = [...chips, { key: pendingKey, value: trimmedValue }];
		}
		pendingKey = null;
		pendingValue = '';
		highlighted = -1;
		focusWords();
	}

	function cancelChip() {
		pendingKey = null;
		pendingValue = '';
		highlighted = -1;
		focusWords();
	}

	function editChip(index: number) {
		const chip = chips[index];
		chips = chips.filter((_, position) => position !== index);
		startChip(chip.key, chip.value);
	}

	function removeChip(index: number) {
		chips = chips.filter((_, position) => position !== index);
		focusWords();
	}

	function runSearch() {
		const parsed = parseSearchText(words);
		chips = [...chips, ...parsed.chips, ...pendingChips];
		words = parsed.words;
		pendingKey = null;
		pendingValue = '';
		const text = buildSearchText(chips, words);
		if (!text) return;
		rememberSearch(text);
		close();
		wordsInput?.blur();
		const params = new URLSearchParams(page.url.pathname === '/search' ? page.url.searchParams : undefined);
		params.set('q', text);
		goto(`/search?${params}`);
	}

	function choose(suggestion: Suggestion) {
		if (suggestion.kind === 'option') {
			words = words.slice(0, words.length - lastWord.length);
			startChip(suggestion.option.key);
		} else if (suggestion.kind === 'value') {
			finishChip(suggestion.value);
		} else if (suggestion.kind === 'recent') {
			const parsed = parseSearchText(suggestion.text);
			chips = parsed.chips;
			words = parsed.words;
			runSearch();
		} else if (suggestion.kind === 'item') {
			rememberSearch(searchText);
			close();
			wordsInput?.blur();
			openItem(suggestion.item, items);
		} else {
			runSearch();
		}
	}

	function submit(event: SubmitEvent) {
		event.preventDefault();
		const chosen = suggestions[highlighted];
		if (chosen) choose(chosen);
		else if (pendingKey) finishChip();
		else runSearch();
	}

	function handleWordsInput() {
		open();
		highlighted = -1;
		const completed = words.match(COMPLETED_CHIP_PATTERN);
		if (completed && findSearchOption(completed[1])) {
			chips = [...chips, { key: completed[1].toLowerCase(), value: completed[2] }];
			words = words.replace(COMPLETED_CHIP_PATTERN, ' ').trimStart();
			return;
		}
		const started = words.match(STARTED_CHIP_PATTERN);
		if (started && findSearchOption(started[1])) {
			words = words.replace(STARTED_CHIP_PATTERN, ' ').trimStart();
			startChip(started[1].toLowerCase());
		}
	}

	function moveHighlight(event: KeyboardEvent): boolean {
		if (event.key === 'ArrowDown') {
			event.preventDefault();
			if (!isOpen) open();
			highlighted = Math.min(highlighted + 1, suggestions.length - 1);
			return true;
		}
		if (event.key === 'ArrowUp') {
			event.preventDefault();
			highlighted = Math.max(highlighted - 1, -1);
			return true;
		}
		return false;
	}

	function handleWordsKeydown(event: KeyboardEvent) {
		if (moveHighlight(event)) return;
		const options = suggestions.filter((suggestion) => suggestion.kind === 'option');
		if (event.key === 'Tab' && !event.shiftKey && lastWord && options.length > 0) {
			event.preventDefault();
			choose(suggestions[highlighted]?.kind === 'option' ? suggestions[highlighted] : options[0]);
		} else if (event.key === 'Backspace' && words === '' && chips.length > 0) {
			event.preventDefault();
			editChip(chips.length - 1);
		} else if (event.key === 'Escape') {
			close();
			wordsInput?.blur();
		}
	}

	function handleValueKeydown(event: KeyboardEvent) {
		if (moveHighlight(event)) return;
		const allowsSpaces = pendingOption !== null && pendingOption.values.length === 0 && pendingOption.key !== 'tag';
		if (event.key === ' ' && pendingValue.trim() && !allowsSpaces && !pendingValue.startsWith('"')) {
			event.preventDefault();
			finishChip();
		} else if (event.key === 'Tab' && !event.shiftKey && pendingValue.trim()) {
			event.preventDefault();
			const chosen = suggestions[highlighted];
			finishChip(chosen?.kind === 'value' ? chosen.value : pendingValue);
		} else if ((event.key === 'Backspace' && pendingValue === '') || event.key === 'Escape') {
			event.preventDefault();
			cancelChip();
		}
	}

	function clearAll() {
		chips = [];
		words = '';
		pendingKey = null;
		pendingValue = '';
		focusWords();
	}

	function clearRecent() {
		forgetRecentSearches();
		recent = [];
	}

	function handleWindowKeydown(event: KeyboardEvent) {
		const target = event.target as HTMLElement | null;
		const isTyping = target?.closest('input, textarea, [contenteditable="true"]');
		const isShortcut = (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k';
		if (isShortcut || (event.key === '/' && !isTyping)) {
			event.preventDefault();
			wordsInput?.focus();
			wordsInput?.select();
		}
	}
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<form
	role="search"
	class="relative w-full max-w-2xl"
	onsubmit={submit}
	onfocusout={(event) => {
		const next = event.relatedTarget as Node | null;
		if (!next || !(event.currentTarget as HTMLElement).contains(next)) close();
	}}
>
	<label
		for={pendingKey ? 'search-chip-value' : 'search-words'}
		class="flex h-8 w-full cursor-text items-center gap-1.5 rounded-md border border-line bg-surface pr-1 pl-2.5 focus-within:border-accent focus-within:shadow-menu"
	>
		<IconSearch class="size-4 shrink-0 text-ink-faint" />
		<div class="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto [scrollbar-width:none]">
			{#each chips as chip, index (index)}
				<SearchChipPill {chip} onedit={() => editChip(index)} onremove={() => removeChip(index)} />
			{/each}
			{#if pendingKey}
				<span class="flex h-6 shrink-0 items-center rounded-sm border border-accent/60 bg-accent-soft pl-1.5 text-[12px]">
					<span class="font-medium text-accent">{pendingKey}:</span>
					<input
						id="search-chip-value"
						bind:this={valueInput}
						bind:value={pendingValue}
						size={Math.max(6, pendingValue.length + 1)}
						autocomplete="off"
						aria-label="Value for {pendingKey}"
						aria-controls="search-suggestions"
						class="h-full bg-transparent px-1 text-ink outline-none"
						onfocus={open}
						oninput={() => (highlighted = -1)}
						onkeydown={handleValueKeydown}
					/>
				</span>
			{/if}
			<input
				id="search-words"
				bind:this={wordsInput}
				bind:value={words}
				type="search"
				role="combobox"
				aria-autocomplete="list"
				placeholder={hasContent ? '' : 'Search Z://'}
				aria-label="Search ZuluDrive"
				aria-expanded={isOpen && suggestions.length > 0}
				aria-controls="search-suggestions"
				autocomplete="off"
				class="h-full min-w-20 flex-1 bg-transparent text-ink outline-none placeholder:text-ink-faint [&::-webkit-search-cancel-button]:hidden"
				onfocus={open}
				oninput={handleWordsInput}
				onkeydown={handleWordsKeydown}
			/>
		</div>
		{#if hasContent}
			<button type="button" class="shrink-0 rounded-sm p-1 text-ink-faint hover:bg-subtle hover:text-ink" aria-label="Clear search" onclick={clearAll}>
				<IconX class="size-3.5" />
			</button>
		{:else}
			<kbd class="hidden shrink-0 rounded-sm border border-line bg-surface px-1.5 py-0.5 font-mono text-[10px] text-ink-faint sm:block">Ctrl K</kbd>
		{/if}
	</label>

	{#if isOpen && suggestions.length > 0}
		<SearchDropdown
			{suggestions}
			{highlighted}
			{hint}
			onhighlight={(index) => (highlighted = index)}
			onchoose={choose}
			onclearrecent={clearRecent}
		/>
	{/if}
</form>
