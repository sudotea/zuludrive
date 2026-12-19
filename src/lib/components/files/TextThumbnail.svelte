<script lang="ts">
	import type { NodeView } from '$lib/api/nodes';
	import { isMarkdown } from '$lib/files/editor-setup';
	import { textSnippet } from '$lib/files/text-snippet';
	import FileIcon from './FileIcon.svelte';

	let { file }: { file: NodeView } = $props();

	const HEADING = /^(#{1,6})\s+/;

	let card: HTMLDivElement | undefined = $state();
	let lines = $state<string[] | null>(null);
	let isVisible = $state(false);

	const markdown = $derived(isMarkdown(file.name));

	$effect(() => {
		if (!card) return;
		const observer = new IntersectionObserver((entries) => {
			if (entries.some((entry) => entry.isIntersecting)) {
				isVisible = true;
				observer.disconnect();
			}
		});
		observer.observe(card);
		return () => observer.disconnect();
	});

	$effect(() => {
		if (!isVisible) return;
		let isCurrent = true;
		textSnippet(file).then((loaded) => {
			if (isCurrent) lines = loaded;
		});
		return () => {
			isCurrent = false;
		};
	});

	function headingLevel(line: string): number {
		return markdown ? (line.match(HEADING)?.[1].length ?? 0) : 0;
	}
</script>

<div bind:this={card} class="absolute inset-0 flex items-center justify-center">
	{#if lines && lines.some((line) => line.trim())}
		<div
			class="absolute inset-2 overflow-hidden rounded-xs bg-surface px-2.5 py-2 shadow-[0_1px_2px_rgb(0_0_0/0.08)] [mask-image:linear-gradient(to_bottom,black_70%,transparent)]"
			aria-hidden="true"
		>
			{#each lines as line, index (index)}
				{@const level = headingLevel(line)}
				{#if level > 0}
					<p class="truncate text-[9px] leading-snug font-semibold text-ink {level === 1 ? 'text-[11px]' : ''}">{line.replace(HEADING, '')}</p>
				{:else}
					<p class="truncate text-[8px] leading-snug text-ink-muted {markdown ? '' : 'font-mono'}">{line || ' '}</p>
				{/if}
			{/each}
		</div>
	{:else}
		<FileIcon category={file.category} class="size-9" />
	{/if}
</div>
