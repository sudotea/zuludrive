<script lang="ts">
	import IconCaretLeft from '~icons/ph/caret-left';
	import IconCaretRight from '~icons/ph/caret-right';
	import IconList from '~icons/ph/list-bullets';
	import IconSearch from '~icons/ph/magnifying-glass';
	import type { NodeView } from '$lib/api/nodes';
	import { openEpub, type EpubBook, type EpubSearchHit } from '$lib/files/epub-book';
	import type { PreviewSource } from '$lib/files/preview-sources';
	import { formatBytes } from '$lib/format';
	import SandboxFrame from './SandboxFrame.svelte';

	let { file, source }: { file: NodeView; source: PreviewSource } = $props();

	const MAX_BOOK_BYTES = 100 * 1024 * 1024;
	const READING_STYLES = `
		body { max-width: 42em; margin: 0 auto; padding: 32px 24px 64px; font: 17px/1.65 Georgia, 'Times New Roman', serif; white-space: normal; }
		img, svg { max-width: 100%; height: auto; }
		td, th { white-space: normal; }
		a { color: #4f46e5; }
	`;

	let book = $state<EpubBook | null>(null);
	let loadError = $state('');
	let chapterIndex = $state(0);
	let frameDocument = $state<Document | null>(null);
	let isContentsOpen = $state(false);
	let searchText = $state('');
	let searchHits = $state<EpubSearchHit[] | null>(null);
	let isSearching = $state(false);
	let shownImageUrls: string[] = [];

	const isTooLarge = $derived(file.size_bytes > MAX_BOOK_BYTES);
	const chapters = $derived(book?.chapters ?? []);

	function releaseImages() {
		shownImageUrls.forEach((url) => URL.revokeObjectURL(url));
		shownImageUrls = [];
	}

	$effect(() => {
		file.id;
		const controller = new AbortController();
		book = null;
		loadError = '';
		chapterIndex = 0;
		searchHits = null;
		if (isTooLarge) return;

		fetch(source.contentUrl(file, false), { credentials: 'same-origin', signal: controller.signal })
			.then(async (response) => {
				if (!response.ok) {
					throw new Error(response.status === 403 ? 'This link does not allow viewing this file' : 'The book could not be loaded');
				}
				book = await openEpub(await response.arrayBuffer());
			})
			.catch((error: unknown) => {
				if (!controller.signal.aborted) loadError = error instanceof Error ? error.message : 'The book could not be loaded';
			});

		return () => {
			controller.abort();
			releaseImages();
		};
	});

	$effect(() => {
		const currentBook = book;
		const target = frameDocument;
		const index = chapterIndex;
		if (!currentBook || !target) return;

		currentBook
			.readChapter(index)
			.then((content) => {
				if (index !== chapterIndex) {
					content.imageUrls.forEach((url) => URL.revokeObjectURL(url));
					return;
				}
				releaseImages();
				shownImageUrls = content.imageUrls;
				const bookStyle = target.createElement('style');
				bookStyle.textContent = content.styles;
				const readingStyle = target.createElement('style');
				readingStyle.textContent = READING_STYLES;
				target.head.querySelectorAll('style[data-book]').forEach((style) => style.remove());
				bookStyle.dataset.book = 'true';
				readingStyle.dataset.book = 'true';
				target.head.append(bookStyle, readingStyle);
				target.body.innerHTML = content.html;
				target.documentElement.scrollTop = 0;
			})
			.catch(() => {
				loadError = 'This page of the book could not be shown';
			});
	});

	function goToChapter(index: number) {
		chapterIndex = Math.min(Math.max(index, 0), chapters.length - 1);
		isContentsOpen = false;
	}

	async function handleSearch(event: SubmitEvent) {
		event.preventDefault();
		if (!book || !searchText.trim()) {
			searchHits = null;
			return;
		}
		isSearching = true;
		try {
			searchHits = await book.search(searchText);
		} finally {
			isSearching = false;
		}
	}

	const navButtonClass =
		'flex size-8 items-center justify-center rounded-md text-white/80 hover:bg-white/10 hover:text-white disabled:pointer-events-none disabled:opacity-30';
</script>

<div class="flex size-full max-w-6xl flex-col gap-1.5">
	{#if isTooLarge}
		<p class="m-auto text-sm text-white/70">Books over {formatBytes(MAX_BOOK_BYTES)} cannot be previewed. Download it to read it.</p>
	{:else if loadError}
		<p class="m-auto text-sm text-white/70">{loadError}</p>
	{:else}
		<div class="flex shrink-0 items-center gap-1 text-white">
			<button
				type="button"
				class={navButtonClass}
				aria-label="Contents and search"
				title="Contents and search"
				aria-expanded={isContentsOpen}
				onclick={() => (isContentsOpen = !isContentsOpen)}
			>
				<IconList class="size-4" />
			</button>
			<p class="min-w-0 flex-1 truncate text-center text-xs text-white/80">
				{chapters[chapterIndex]?.title ?? ''}
				{#if chapters.length > 0}
					<span class="text-white/50">({chapterIndex + 1} of {chapters.length})</span>
				{/if}
			</p>
			<button
				type="button"
				class={navButtonClass}
				aria-label="Previous page"
				title="Previous page"
				disabled={chapterIndex === 0}
				onclick={() => goToChapter(chapterIndex - 1)}
			>
				<IconCaretLeft class="size-4" />
			</button>
			<button
				type="button"
				class={navButtonClass}
				aria-label="Next page"
				title="Next page"
				disabled={chapterIndex >= chapters.length - 1}
				onclick={() => goToChapter(chapterIndex + 1)}
			>
				<IconCaretRight class="size-4" />
			</button>
		</div>

		<div class="relative flex min-h-0 flex-1 gap-2">
			{#if isContentsOpen}
				<aside
					class="absolute inset-y-0 left-0 z-10 flex w-72 max-w-full flex-col gap-2 overflow-hidden rounded-md bg-surface p-2 text-ink shadow-lg sm:static sm:shadow-none"
				>
					<form class="flex gap-1" onsubmit={handleSearch}>
						<input
							bind:value={searchText}
							placeholder="Search in this book"
							aria-label="Search in this book"
							class="h-7 min-w-0 flex-1 rounded-md border border-line-strong bg-field px-2 text-[13px] outline-none focus:border-accent"
						/>
						<button type="submit" class="rounded-md px-2 hover:bg-subtle" aria-label="Search" disabled={isSearching}>
							<IconSearch class="size-4" />
						</button>
					</form>
					<div class="min-h-0 flex-1 overflow-y-auto text-[13px]">
						{#if searchHits}
							<p class="px-1.5 pb-1 text-[11px] text-ink-faint">
								{searchHits.length === 0 ? 'No matches' : `${searchHits.length} matches`}
							</p>
							{#each searchHits as hit, hitIndex (hitIndex)}
								<button
									type="button"
									class="block w-full rounded-sm px-1.5 py-1 text-left hover:bg-subtle"
									onclick={() => goToChapter(hit.chapterIndex)}
								>
									<span class="block text-[11px] text-ink-faint">{chapters[hit.chapterIndex]?.title}</span>
									<span class="block">{hit.excerpt}</span>
								</button>
							{/each}
						{:else}
							{#each chapters as chapter, index (chapter.path)}
								<button
									type="button"
									class="block w-full truncate rounded-sm px-1.5 py-1 text-left hover:bg-subtle {index === chapterIndex
										? 'font-medium text-accent'
										: ''}"
									onclick={() => goToChapter(index)}
								>
									{chapter.title}
								</button>
							{/each}
						{/if}
					</div>
				</aside>
			{/if}
			{#key file.id}
				<div class="relative min-h-0 min-w-0 flex-1">
					<SandboxFrame onready={(loaded) => (frameDocument = loaded)} />
					{#if !book}
						<p class="absolute inset-0 flex items-center justify-center text-sm text-ink-faint">Loading...</p>
					{/if}
				</div>
			{/key}
		</div>
	{/if}
</div>
