<script lang="ts">
	import { tick } from 'svelte';
	import IconCaretLeft from '~icons/ph/caret-left';
	import IconCaretRight from '~icons/ph/caret-right';
	import type { NodeView } from '$lib/api/nodes';
	import type { PreviewSource } from '$lib/files/preview-sources';
	import { formatBytes } from '$lib/format';

	type Props = {
		file: NodeView;
		source: PreviewSource;
	};

	type Viewer = {
		loadFile: (file: File) => Promise<unknown>;
		render: () => Promise<unknown>;
		nextSlide: () => Promise<unknown>;
		previousSlide: () => Promise<unknown>;
		getSlideCount: () => number;
		getCurrentSlideIndex: () => number;
	};

	let { file, source }: Props = $props();

	const MAX_PRESENTATION_BYTES = 50 * 1024 * 1024;
	const CANVAS_WIDTH = 1600;
	const DEFAULT_ASPECT = 9 / 16;
	const SLIDE_SIZE_PATTERN = /<p:sldSz\b[^>]*\bcx="(\d+)"[^>]*\bcy="(\d+)"/;

	let canvas: HTMLCanvasElement | undefined = $state();
	let viewer = $state<Viewer | null>(null);
	let slideIndex = $state(0);
	let slideCount = $state(0);
	let loadError = $state('');
	let isBusy = $state(true);
	let canvasHeight = $state(Math.round(CANVAS_WIDTH * DEFAULT_ASPECT));

	const isTooLarge = $derived(file.size_bytes > MAX_PRESENTATION_BYTES);

	async function slideAspect(bytes: ArrayBuffer): Promise<number> {
		const { default: JSZip } = await import('jszip');
		const archive = await JSZip.loadAsync(bytes);
		const presentation = await archive.file('ppt/presentation.xml')?.async('string');
		const match = presentation?.match(SLIDE_SIZE_PATTERN);
		const width = Number(match?.[1]);
		const height = Number(match?.[2]);
		return width > 0 && height > 0 ? height / width : DEFAULT_ASPECT;
	}

	async function createViewer(target: HTMLCanvasElement): Promise<Viewer> {
		const [{ default: JSZip }, { PPTXViewer }] = await Promise.all([import('jszip'), import('pptxviewjs')]);
		(globalThis as { JSZip?: unknown }).JSZip = JSZip;
		return new PPTXViewer({ canvas: target }) as unknown as Viewer;
	}

	$effect(() => {
		file.id;
		const target = canvas;
		if (!target || isTooLarge) return;
		const controller = new AbortController();
		viewer = null;
		loadError = '';
		slideIndex = 0;
		slideCount = 0;
		isBusy = true;

		(async () => {
			const response = await fetch(source.contentUrl(file, false), { credentials: 'same-origin', signal: controller.signal });
			if (!response.ok) throw new Error('The presentation could not be loaded');
			const bytes = await response.arrayBuffer();
			canvasHeight = Math.round(CANVAS_WIDTH * (await slideAspect(bytes)));
			await tick();
			const created = await createViewer(target);
			await created.loadFile(new File([bytes], file.name));
			await created.render();
			if (controller.signal.aborted) return;
			viewer = created;
			slideCount = created.getSlideCount();
			slideIndex = created.getCurrentSlideIndex();
		})()
			.catch((error: unknown) => {
				if (!controller.signal.aborted) {
					loadError = error instanceof Error ? error.message : 'The presentation could not be shown';
				}
			})
			.finally(() => {
				if (!controller.signal.aborted) isBusy = false;
			});

		return () => controller.abort();
	});

	async function move(step: 1 | -1) {
		if (!viewer || isBusy) return;
		isBusy = true;
		try {
			await (step > 0 ? viewer.nextSlide() : viewer.previousSlide());
			slideIndex = viewer.getCurrentSlideIndex();
		} finally {
			isBusy = false;
		}
	}
</script>

{#if isTooLarge}
	<p class="text-sm text-white/70">Presentations over {formatBytes(MAX_PRESENTATION_BYTES)} cannot be shown here. Download it instead.</p>
{:else if loadError}
	<p class="text-sm text-white/70">{loadError}</p>
{:else}
	<div class="flex size-full max-w-6xl flex-col items-center justify-center gap-2">
		<canvas
			bind:this={canvas}
			width={CANVAS_WIDTH}
			height={canvasHeight}
			class="h-auto max-h-[calc(100dvh-10rem)] w-auto max-w-full rounded-md {viewer ? '' : 'opacity-0'}"
		></canvas>
		{#if slideCount > 1}
			<div class="flex items-center gap-2 text-white/80">
				<button
					type="button"
					class="flex size-8 items-center justify-center rounded-md hover:bg-white/10 disabled:opacity-30"
					aria-label="Previous slide"
					disabled={isBusy || slideIndex <= 0}
					onclick={() => move(-1)}
				>
					<IconCaretLeft class="size-5" />
				</button>
				<span class="font-mono text-[12px]">{slideIndex + 1} / {slideCount}</span>
				<button
					type="button"
					class="flex size-8 items-center justify-center rounded-md hover:bg-white/10 disabled:opacity-30"
					aria-label="Next slide"
					disabled={isBusy || slideIndex >= slideCount - 1}
					onclick={() => move(1)}
				>
					<IconCaretRight class="size-5" />
				</button>
			</div>
		{/if}
	</div>
{/if}
