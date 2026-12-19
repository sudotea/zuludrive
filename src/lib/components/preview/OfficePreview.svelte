<script lang="ts">
	import type { NodeView } from '$lib/api/nodes';
	import type { PreviewSource } from '$lib/files/preview-sources';
	import { formatBytes } from '$lib/format';
	import SandboxFrame from './SandboxFrame.svelte';

	type Props = {
		file: NodeView;
		source: PreviewSource;
		format: 'document' | 'spreadsheet';
	};

	let { file, source, format }: Props = $props();

	const MAX_OFFICE_BYTES = 30 * 1024 * 1024;

	type Sheet = { name: string; html: string };

	let fileBytes = $state<ArrayBuffer | null>(null);
	let loadError = $state('');
	let sheets = $state<Sheet[]>([]);
	let activeSheetIndex = $state(0);
	let frameDocument = $state<Document | null>(null);

	const isTooLarge = $derived(file.size_bytes > MAX_OFFICE_BYTES);

	$effect(() => {
		file.id;
		const controller = new AbortController();
		fileBytes = null;
		loadError = '';
		sheets = [];
		activeSheetIndex = 0;
		if (isTooLarge) return;

		fetch(source.contentUrl(file, false), { credentials: 'same-origin', signal: controller.signal })
			.then(async (response) => {
				if (!response.ok) {
					throw new Error(response.status === 403 ? 'This link does not allow viewing this file' : 'The file could not be loaded');
				}
				fileBytes = await response.arrayBuffer();
			})
			.catch((error: unknown) => {
				if (!controller.signal.aborted) loadError = error instanceof Error ? error.message : 'The file could not be loaded';
			});

		return () => controller.abort();
	});

	async function renderDocument(bytes: ArrayBuffer, target: Document) {
		const { renderAsync } = await import('docx-preview');
		target.body.replaceChildren();
		await renderAsync(bytes, target.body, target.head, {
			inWrapper: true,
			ignoreLastRenderedPageBreak: true,
			experimental: false
		});
	}

	async function readSheets(bytes: ArrayBuffer): Promise<Sheet[]> {
		const XLSX = await import('xlsx');
		const workbook = XLSX.read(bytes, { type: 'array', cellHTML: false });
		return workbook.SheetNames.map((name) => ({
			name,
			html: XLSX.utils.sheet_to_html(workbook.Sheets[name], { header: '', footer: '' })
		}));
	}

	function showSheet(target: Document, sheet: Sheet | undefined) {
		const parsed = new DOMParser().parseFromString(sheet?.html ?? '', 'text/html');
		parsed.querySelectorAll('script, iframe, object, embed, link, meta').forEach((element) => element.remove());
		target.body.replaceChildren(...[...parsed.body.childNodes].map((node) => target.importNode(node, true)));
	}

	$effect(() => {
		const bytes = fileBytes;
		const target = frameDocument;
		if (!bytes || !target) return;

		const render = async () => {
			if (format === 'document') {
				await renderDocument(bytes, target);
			} else {
				sheets = await readSheets(bytes);
				showSheet(target, sheets[0]);
			}
		};
		render().catch(() => {
			loadError = 'This file could not be shown. Download it to open it.';
		});
	});

	function selectSheet(index: number) {
		activeSheetIndex = index;
		if (frameDocument) showSheet(frameDocument, sheets[index]);
	}
</script>

<div class="flex size-full max-w-5xl flex-col gap-1.5">
	{#if isTooLarge}
		<p class="m-auto text-sm text-white/70">Files over {formatBytes(MAX_OFFICE_BYTES)} cannot be previewed. Download it to open it.</p>
	{:else if loadError}
		<p class="m-auto text-sm text-white/70">{loadError}</p>
	{:else}
		{#key file.id}
			<div class="relative min-h-0 flex-1">
				<SandboxFrame onready={(loaded) => (frameDocument = loaded)} />
				{#if !fileBytes}
					<p class="absolute inset-0 flex items-center justify-center text-sm text-ink-faint">Loading...</p>
				{/if}
			</div>
		{/key}
		{#if sheets.length > 1}
			<nav class="flex shrink-0 gap-1 overflow-x-auto" aria-label="Sheets">
				{#each sheets as sheet, index (sheet.name)}
					<button
						type="button"
						class="shrink-0 rounded-sm px-2.5 py-1 text-xs {index === activeSheetIndex
							? 'bg-white text-neutral-900'
							: 'bg-white/10 text-white/80 hover:bg-white/20'}"
						onclick={() => selectSheet(index)}
					>
						{sheet.name}
					</button>
				{/each}
			</nav>
		{/if}
	{/if}
</div>
