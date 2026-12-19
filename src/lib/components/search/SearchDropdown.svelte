<script lang="ts" module>
	import type { NodeView } from '$lib/api/nodes';
	import type { SearchOption } from '$lib/files/search-options';

	export type Suggestion =
		| { kind: 'option'; option: SearchOption }
		| { kind: 'value'; value: string; label: string }
		| { kind: 'search'; text: string }
		| { kind: 'recent'; text: string }
		| { kind: 'item'; item: NodeView };
</script>

<script lang="ts">
	import IconClock from '~icons/ph/clock-counter-clockwise';
	import IconSearch from '~icons/ph/magnifying-glass';
	import IconCaretRight from '~icons/ph/caret-right';
	import FileIcon from '$lib/components/files/FileIcon.svelte';

	type Props = {
		suggestions: Suggestion[];
		highlighted: number;
		hint?: string;
		onhighlight: (index: number) => void;
		onchoose: (suggestion: Suggestion) => void;
		onclearrecent: () => void;
	};

	let { suggestions, highlighted, hint, onhighlight, onchoose, onclearrecent }: Props = $props();

	function heading(index: number): string | null {
		const current = suggestions[index].kind;
		const previous = index > 0 ? suggestions[index - 1].kind : null;
		if (current === previous) return null;
		if (current === 'option') return 'Search options';
		if (current === 'recent') return 'Recent searches';
		if (current === 'item') return 'Files and folders';
		return null;
	}

	function rowClass(index: number): string {
		return `flex w-full items-center gap-3 rounded-sm px-2.5 py-1.5 text-left text-[13px] ${
			index === highlighted ? 'bg-subtle' : 'hover:bg-subtle'
		}`;
	}
</script>

<div
	id="search-suggestions"
	class="absolute top-full right-0 left-0 z-50 mt-1 max-h-[70vh] overflow-y-auto rounded-md border border-line bg-surface p-1 shadow-menu"
	role="listbox"
>
	{#if hint}
		<p class="px-2.5 pt-1.5 pb-1 text-[11px] text-ink-faint">{hint}</p>
	{/if}
	{#each suggestions as suggestion, index (index)}
		{@const title = heading(index)}
		{#if title}
			<div class="flex items-center justify-between px-2.5 pt-2 pb-1">
				<p class="text-[11px] font-semibold tracking-wide text-ink-faint uppercase">{title}</p>
				{#if suggestion.kind === 'recent'}
					<button type="button" class="text-[11px] text-ink-faint hover:text-ink hover:underline" onclick={onclearrecent}>
						Clear
					</button>
				{/if}
			</div>
		{/if}
		<button
			type="button"
			role="option"
			aria-selected={index === highlighted}
			class={rowClass(index)}
			onmouseenter={() => onhighlight(index)}
			onmousedown={(event) => event.preventDefault()}
			onclick={() => onchoose(suggestion)}
		>
			{#if suggestion.kind === 'option'}
				{@const OptionIcon = suggestion.option.icon}
				<OptionIcon class="size-4 shrink-0 text-accent" />
				<span class="font-mono font-medium">{suggestion.option.key}:</span>
				<span class="ml-auto min-w-0 truncate text-xs text-ink-faint">{suggestion.option.description}</span>
			{:else if suggestion.kind === 'value'}
				<IconCaretRight class="size-4 shrink-0 text-ink-faint" />
				<span class="min-w-0 flex-1 truncate">{suggestion.label}</span>
				<span class="font-mono text-[11px] text-ink-faint">{suggestion.value}</span>
			{:else if suggestion.kind === 'search'}
				<IconSearch class="size-4 shrink-0 text-ink-faint" />
				<span class="min-w-0 flex-1 truncate">Search for <span class="font-medium">{suggestion.text}</span></span>
				<kbd class="font-mono text-[10px] text-ink-faint">Enter</kbd>
			{:else if suggestion.kind === 'recent'}
				<IconClock class="size-4 shrink-0 text-ink-faint" />
				<span class="min-w-0 flex-1 truncate">{suggestion.text}</span>
			{:else}
				<FileIcon category={suggestion.item.kind === 'folder' ? 'folder' : suggestion.item.category} color={suggestion.item.color} />
				<span class="min-w-0 flex-1 truncate">{suggestion.item.name}</span>
			{/if}
		</button>
	{/each}
</div>
