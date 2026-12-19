<script lang="ts">
	import type { NodeView } from '$lib/api/nodes';
	import type { PreviewSource } from '$lib/files/preview-sources';

	let { file, source }: { file: NodeView; source: PreviewSource } = $props();

	const SAMPLE_SIZES = [12, 16, 24, 36, 56];
	const ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz 0123456789 !?&@#';

	let familyName = $state('');
	let loadError = $state('');
	let sampleText = $state('The quick brown fox jumps over the lazy dog');

	$effect(() => {
		const name = `preview-${file.id}`;
		const fontFace = new FontFace(name, `url("${source.contentUrl(file, false)}")`);
		let isCurrent = true;
		familyName = '';
		loadError = '';

		fontFace
			.load()
			.then((loaded) => {
				if (!isCurrent) return;
				document.fonts.add(loaded);
				familyName = name;
			})
			.catch(() => {
				if (isCurrent) loadError = 'This font could not be loaded';
			});

		return () => {
			isCurrent = false;
			document.fonts.delete(fontFace);
		};
	});
</script>

<div class="flex size-full max-w-4xl flex-col overflow-hidden rounded-md bg-surface text-ink">
	{#if loadError}
		<p class="m-auto p-4 text-ink-muted">{loadError}</p>
	{:else if !familyName}
		<p class="m-auto p-4 text-ink-faint">Loading font...</p>
	{:else}
		<div class="shrink-0 p-3">
			<input
				bind:value={sampleText}
				aria-label="Sample text"
				class="h-8 w-full rounded-md border border-line-strong bg-field px-2.5 outline-none focus:border-accent"
			/>
		</div>
		<div class="min-h-0 flex-1 space-y-4 overflow-y-auto px-4 pb-4" style="font-family: '{familyName}'">
			<p class="text-xl break-words">{ALPHABET}</p>
			{#each SAMPLE_SIZES as size (size)}
				<div>
					<p class="font-mono text-[10px] text-ink-faint" style="font-family: var(--font-mono)">{size}px</p>
					<p class="break-words" style="font-size: {size}px; line-height: 1.25">{sampleText}</p>
				</div>
			{/each}
		</div>
	{/if}
</div>
