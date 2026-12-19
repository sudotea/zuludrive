<script lang="ts">
	import type { NodeView } from '$lib/api/nodes';
	import { MAX_HIGHLIGHT_BYTES, highlightCode, languageForFile } from '$lib/files/code-highlight';
	import type { PreviewSource } from '$lib/files/preview-sources';
	import { formatBytes } from '$lib/format';
	import { isMarkdown } from '$lib/files/editor-setup';
	import MarkdownPreview from '$lib/components/editor/MarkdownPreview.svelte';

	let { file, source }: { file: NodeView; source: PreviewSource } = $props();

	const MAX_PREVIEW_BYTES = 512 * 1024;

	let text = $state('');
	let highlightedHtml = $state('');
	let isLoading = $state(true);
	let loadError = $state('');
	let showsSource = $state(false);

	const rendersMarkdown = $derived(isMarkdown(file.name) && !showsSource);

	const isTruncated = $derived(file.size_bytes > MAX_PREVIEW_BYTES);
	const lines = $derived(text.split('\n'));

	async function load(signal: AbortSignal) {
		const response = await fetch(source.contentUrl(file, false), {
			credentials: 'same-origin',
			headers: { Range: `bytes=0-${MAX_PREVIEW_BYTES - 1}` },
			signal
		});
		if (!response.ok) {
			throw new Error(response.status === 403 ? 'This link does not allow viewing this file' : 'The file could not be loaded');
		}
		const loadedText = new TextDecoder('utf-8', { fatal: false }).decode(await response.arrayBuffer());
		if (signal.aborted) return;
		text = loadedText;
		isLoading = false;

		const language = languageForFile(file.name);
		if (language && loadedText.length <= MAX_HIGHLIGHT_BYTES) {
			const html = await highlightCode(loadedText, language).catch(() => '');
			if (!signal.aborted) highlightedHtml = html;
		}
	}

	$effect(() => {
		file.id;
		const controller = new AbortController();
		isLoading = true;
		loadError = '';
		text = '';
		highlightedHtml = '';

		load(controller.signal).catch((error: unknown) => {
			if (!controller.signal.aborted) {
				loadError = error instanceof Error ? error.message : 'The file could not be loaded';
				isLoading = false;
			}
		});

		return () => controller.abort();
	});
</script>

<div class="flex size-full max-w-5xl flex-col overflow-hidden rounded-md bg-surface text-ink" translate="no">
	{#if isLoading}
		<p class="p-4 text-ink-faint">Loading...</p>
	{:else if loadError}
		<p class="p-4 text-danger">{loadError}</p>
	{:else}
		{#if isMarkdown(file.name)}
			<div class="flex shrink-0 justify-end px-3 pt-2">
				<button type="button" class="rounded-sm px-2 py-0.5 text-xs text-accent hover:bg-subtle" onclick={() => (showsSource = !showsSource)}>
					{showsSource ? 'Show formatted' : 'Show source'}
				</button>
			</div>
		{/if}
		<div class="min-h-0 flex-1 overflow-auto {rendersMarkdown ? '' : 'py-2'}">
			{#if rendersMarkdown}
				<MarkdownPreview {text} />
			{:else if highlightedHtml}
				<div class="code-preview font-mono text-[12px] leading-5">
					{@html highlightedHtml}
				</div>
			{:else}
				<table class="w-full border-collapse font-mono text-[12px] leading-5">
					<tbody>
						{#each lines as line, lineIndex (lineIndex)}
							<tr>
								<td class="w-px pr-3 pl-3 text-right align-top text-ink-faint tabular-nums select-none">{lineIndex + 1}</td>
								<td class="pr-4 break-all whitespace-pre-wrap">{line}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			{/if}
		</div>
		{#if isTruncated}
			<p class="shrink-0 bg-subtle px-3 py-1.5 text-xs text-ink-muted">
				Showing the first {formatBytes(MAX_PREVIEW_BYTES)} of {formatBytes(file.size_bytes)}. Download the file to see all of it.
			</p>
		{/if}
	{/if}
</div>
