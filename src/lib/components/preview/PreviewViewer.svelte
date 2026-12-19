<script lang="ts">
	import IconCaretLeft from '~icons/ph/caret-left-bold';
	import IconCaretRight from '~icons/ph/caret-right-bold';
	import IconClockCounter from '~icons/ph/clock-counter-clockwise';
	import IconDownload from '~icons/ph/download-simple';
	import IconInfo from '~icons/ph/info';
	import IconEdit from '~icons/ph/pencil-line';
	import { isEditable } from '$lib/files/editor-setup';
	import { goto } from '$app/navigation';
	import IconOffice from '~icons/ph/file-doc';
	import { isOfficeFile } from '$lib/api/office';
	import { site } from '$lib/stores/site.svelte';
	import IconShare from '~icons/ph/share-network';
	import IconX from '~icons/ph/x-bold';
	import { downloadFrom } from '$lib/files/preview-sources';
	import { formatBytes } from '$lib/format';
	import { preview } from '$lib/stores/preview.svelte';
	import FileIcon from '$lib/components/files/FileIcon.svelte';
	import ArchivePreview from './ArchivePreview.svelte';
	import DetailsPanel from './DetailsPanel.svelte';
	import EpubPreview from './EpubPreview.svelte';
	import FontPreview from './FontPreview.svelte';
	import FileDetailsCard from './FileDetailsCard.svelte';
	import ImagePreview from './ImagePreview.svelte';
	import MediaPreview from './MediaPreview.svelte';
	import OfficePreview from './OfficePreview.svelte';
	import PresentationPreview from './PresentationPreview.svelte';
	import TextPreview from './TextPreview.svelte';

	type PreviewKind =
		| 'image'
		| 'media'
		| 'pdf'
		| 'text'
		| 'document'
		| 'spreadsheet'
		| 'presentation'
		| 'archive'
		| 'font'
		| 'book'
		| 'none';

	const TEXT_CATEGORIES = ['text', 'code'];
	const SPREADSHEET_EXTENSIONS = ['xlsx', 'xls', 'ods', 'csv', 'tsv'];
	const ARCHIVE_EXTENSIONS = ['zip', 'jar', 'apk', 'cbz', 'tar', 'tgz', '7z'];
	const FONT_EXTENSIONS = ['ttf', 'otf', 'woff', 'woff2'];
	const MAX_TEXT_FILE_BYTES = 20 * 1024 * 1024;

	const file = $derived(preview.current);
	const source = $derived(preview.source);
	const canOpenInOffice = $derived(!!file && !!source.onedit && site.officeEditingAvailable && isOfficeFile(file.name));

	function openInOffice(fileId: string) {
		preview.close();
		goto(`/office/${encodeURIComponent(fileId)}`);
	}

	const kind = $derived.by<PreviewKind>(() => {
		if (!file) return 'none';
		if (file.category === 'image') return 'image';
		if (file.category === 'video' || file.category === 'audio') return 'media';
		if (file.category === 'pdf') return 'pdf';
		const extension = file.name.split('.').pop()?.toLowerCase() ?? '';
		if (extension === 'docx') return 'document';
		if (SPREADSHEET_EXTENSIONS.includes(extension)) return 'spreadsheet';
		if (extension === 'pptx') return 'presentation';
		if (extension === 'epub') return 'book';
		if (ARCHIVE_EXTENSIONS.includes(extension) || file.name.toLowerCase().endsWith('.tar.gz')) return 'archive';
		if (FONT_EXTENSIONS.includes(extension)) return 'font';
		if (TEXT_CATEGORIES.includes(file.category) && file.size_bytes <= MAX_TEXT_FILE_BYTES) return 'text';
		return 'none';
	});

	const controlClass =
		'flex size-8 shrink-0 items-center justify-center rounded-md text-white/80 hover:bg-white/10 hover:text-white disabled:pointer-events-none disabled:opacity-30';

	function handleKeydown(event: KeyboardEvent) {
		if (!file) return;
		const target = event.target as HTMLElement | null;
		if (target?.closest('video, audio, input, textarea')) return;
		const actions: Record<string, () => void> = {
			Escape: () => preview.close(),
			ArrowLeft: () => preview.previous(),
			ArrowRight: () => preview.next(),
			i: () => preview.toggleDetails()
		};
		const action = actions[event.key];
		if (action) {
			event.preventDefault();
			action();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if file}
	<div
		class="fixed inset-0 z-50 flex flex-col bg-neutral-950/95"
		role="dialog"
		aria-modal="true"
		aria-label="Preview of {file.name}"
	>
		<header class="flex h-12 shrink-0 items-center gap-1 px-2 text-white sm:px-3">
			<FileIcon category={file.category} class="mr-1 size-5 shrink-0" />
			<div class="min-w-0 flex-1">
				<p class="truncate text-[13px] font-medium">{file.name}</p>
				<p class="truncate font-mono text-[10px] text-white/50">
					{formatBytes(file.size_bytes)}{preview.files.length > 1 ? `, ${preview.index + 1} of ${preview.files.length}` : ''}
				</p>
			</div>
			{#if canOpenInOffice}
				<button
					type="button"
					class="{controlClass} w-auto gap-1.5 px-2.5 text-[13px]"
					title="Open in office editor"
					onclick={() => openInOffice(file.id)}
				>
					<IconOffice class="size-4" />
					<span class="hidden sm:inline">Open in editor</span>
				</button>
			{/if}
			{#if source.onedit && isEditable(file)}
				<button
					type="button"
					class="{controlClass} w-auto gap-1.5 px-2.5 text-[13px]"
					title="Edit"
					onclick={() => source.onedit?.(file)}
				>
					<IconEdit class="size-4" />
					<span class="hidden sm:inline">Edit</span>
				</button>
			{/if}
			{#if source.onshare}
				<button type="button" class={controlClass} aria-label="Share" title="Share" onclick={() => source.onshare?.(file)}>
					<IconShare class="size-5" />
				</button>
			{/if}
			{#if source.onversions}
				<button
					type="button"
					class={controlClass}
					aria-label="Version history"
					title="Version history"
					onclick={() => source.onversions?.(file)}
				>
					<IconClockCounter class="size-5" />
				</button>
			{/if}
			{#if source.canDownload}
				<button type="button" class={controlClass} aria-label="Download" title="Download" onclick={() => downloadFrom(source, file)}>
					<IconDownload class="size-5" />
				</button>
			{/if}
			<button
				type="button"
				class="{controlClass} {preview.isDetailsOpen ? 'bg-white/15 text-white' : ''}"
				aria-label="Details"
				aria-pressed={preview.isDetailsOpen}
				title="Details (I)"
				onclick={() => preview.toggleDetails()}
			>
				<IconInfo class="size-5" />
			</button>
			<button type="button" class={controlClass} aria-label="Close preview" title="Close (Esc)" onclick={() => preview.close()}>
				<IconX class="size-5" />
			</button>
		</header>

		<div class="flex min-h-0 flex-1 flex-col gap-2 px-2 pb-2 sm:flex-row">
			<div class="relative flex min-h-0 min-w-0 flex-1 items-center justify-center sm:px-12">
				{#if kind === 'image'}
					<ImagePreview {file} {source} />
				{:else if kind === 'media'}
					<MediaPreview {file} {source} />
				{:else if kind === 'pdf'}
					{#key file.id}
						<iframe src={source.contentUrl(file, true)} title={file.name} class="size-full max-w-5xl rounded-md bg-white"></iframe>
					{/key}
				{:else if kind === 'text'}
					<TextPreview {file} {source} />
				{:else if kind === 'archive'}
					<ArchivePreview {file} {source} />
				{:else if kind === 'font'}
					<FontPreview {file} {source} />
				{:else if kind === 'book'}
					<EpubPreview {file} {source} />
				{:else if kind === 'presentation'}
					<PresentationPreview {file} {source} />
				{:else if kind === 'document' || kind === 'spreadsheet'}
					<OfficePreview {file} {source} format={kind} />
				{:else}
					<FileDetailsCard {file} {source} />
				{/if}

				{#if preview.files.length > 1}
					<button
						type="button"
						class="{controlClass} absolute top-1/2 left-0 size-10 -translate-y-1/2 bg-black/40"
						aria-label="Previous file"
						disabled={!preview.hasPrevious}
						onclick={() => preview.previous()}
					>
						<IconCaretLeft class="size-5" />
					</button>
					<button
						type="button"
						class="{controlClass} absolute top-1/2 right-0 size-10 -translate-y-1/2 bg-black/40"
						aria-label="Next file"
						disabled={!preview.hasNext}
						onclick={() => preview.next()}
					>
						<IconCaretRight class="size-5" />
					</button>
				{/if}
			</div>

			{#if preview.isDetailsOpen}
				<DetailsPanel {file} showComments={!!source.onshare} />
			{/if}
		</div>
	</div>
{/if}
