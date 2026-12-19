<script lang="ts">
	import IconEmpty from '~icons/ph/magnifying-glass-duotone';
	import { errorMessage } from '$lib/api/client';
	import type { NodeView } from '$lib/api/nodes';
	import { searchShared, type SharedSearchResults } from '$lib/api/shares';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FileIcon from '$lib/components/files/FileIcon.svelte';
	import SearchSnippet from '$lib/components/files/SearchSnippet.svelte';

	const SEARCH_DELAY_MS = 250;

	type Props = {
		token: string;
		text: string;
		onopenfolder: (folderId: string) => void;
		onopenfile: (file: NodeView, siblings: NodeView[]) => void;
	};

	let { token, text = $bindable(), onopenfolder, onopenfile }: Props = $props();

	let results = $state<SharedSearchResults | null>(null);
	let searchError = $state('');
	let requestNumber = 0;

	const files = $derived(results?.items.map((hit) => hit.item).filter((item) => item.kind === 'file') ?? []);

	$effect(() => {
		const current = text.trim();
		const thisRequest = ++requestNumber;
		if (!current) {
			results = null;
			return;
		}
		const timer = setTimeout(async () => {
			try {
				const found = await searchShared(token, current);
				if (thisRequest === requestNumber) {
					results = found;
					searchError = '';
				}
			} catch (error) {
				if (thisRequest === requestNumber) searchError = errorMessage(error);
			}
		}, SEARCH_DELAY_MS);
		return () => clearTimeout(timer);
	});

	function open(item: NodeView) {
		if (item.kind === 'folder') {
			text = '';
			onopenfolder(item.id);
		} else {
			onopenfile(item, files);
		}
	}
</script>

{#if searchError}
	<div class="px-2 py-2"><FormError message={searchError} /></div>
{:else if results && results.items.length === 0}
	<EmptyState icon={IconEmpty} title="No matches" description="Try other words" />
{:else if results}
	<ul class="pt-1">
		{#each results.items as hit (hit.item.id)}
			<li>
				<button
					type="button"
					class="flex w-full min-w-0 items-center gap-2 rounded-sm px-2 py-1.5 text-left hover:bg-subtle"
					onclick={() => open(hit.item)}
				>
					<FileIcon category={hit.item.kind === 'folder' ? 'folder' : hit.item.category} />
					<span class="flex min-w-0 flex-1 flex-col">
						<span class="truncate">{hit.item.name}</span>
						{#if results.snippets[hit.item.id]}
							<SearchSnippet snippet={results.snippets[hit.item.id]} />
						{/if}
					</span>
					<span class="hidden max-w-[40%] truncate font-mono text-[11px] text-ink-faint sm:block">
						{hit.location ? `/${hit.location}` : '/'}
					</span>
				</button>
			</li>
		{/each}
	</ul>
{/if}
