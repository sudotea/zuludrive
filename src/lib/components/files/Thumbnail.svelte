<script lang="ts">
	import IconPlay from '~icons/ph/play-fill';
	import { previewContentUrl, thumbnailUrl, type NodeView } from '$lib/api/nodes';
	import { thumbnailFromStoredDrawing } from '$lib/drawing/thumbnail';
	import { thumbnailFromStoredFile } from '$lib/files/video-thumbnail';
	import FileIcon from './FileIcon.svelte';
	import TextThumbnail from './TextThumbnail.svelte';

	let { file, compact = false }: { file: NodeView; compact?: boolean } = $props();

	const THUMBNAIL_CATEGORIES = ['image', 'video', 'audio', 'pdf', 'document', 'spreadsheet', 'presentation', 'drawing'];
	const TEXT_CATEGORIES = ['text', 'code'];
	const PAGE_CATEGORIES = ['pdf', 'document', 'spreadsheet', 'presentation'];

	let hasFailed = $state(false);
	let hasLoaded = $state(false);
	let attempt = $state(0);

	const canHaveThumbnail = $derived(THUMBNAIL_CATEGORIES.includes(file.category) && !file.is_locked);
	const isVideo = $derived(file.category === 'video');
	const isDrawing = $derived(file.category === 'drawing');
	const isSvg = $derived(file.mime === 'image/svg+xml');
	const hasWhiteBackground = $derived(isDrawing || isSvg);
	const showsText = $derived(!compact && TEXT_CATEGORIES.includes(file.category));
	const iconClass = $derived(compact ? 'size-5' : 'size-9');
	const isPage = $derived(PAGE_CATEGORIES.includes(file.category));
	const source = $derived(
		isSvg ? previewContentUrl(file) : `${thumbnailUrl(file)}${attempt > 0 ? `&attempt=${attempt}` : ''}`
	);

	let shownVersion = '';

	$effect(() => {
		const version = `${file.id}:${file.updated_at}`;
		if (version === shownVersion) return;
		shownVersion = version;
		hasFailed = false;
		hasLoaded = false;
		attempt = 0;
	});

	async function handleError() {
		if (isVideo && attempt === 0 && (await thumbnailFromStoredFile(file))) {
			attempt += 1;
			return;
		}
		if (isDrawing && attempt === 0 && (await thumbnailFromStoredDrawing(file))) {
			attempt += 1;
			return;
		}
		hasFailed = true;
	}
</script>

{#if showsText}
	<TextThumbnail {file} />
{:else if canHaveThumbnail && !hasFailed}
	{#if !hasLoaded}
		<FileIcon category={file.category} class="absolute {iconClass}" />
	{/if}
	<img
		src={source}
		alt=""
		loading="lazy"
		decoding="async"
		draggable="false"
		class="size-full transition-opacity {hasWhiteBackground ? `bg-white object-contain ${compact ? 'p-0.5' : 'p-2'}` : 'object-cover'} {isPage ? 'object-top' : ''} {hasLoaded ? 'opacity-100' : 'opacity-0'}"
		onload={() => (hasLoaded = true)}
		onerror={handleError}
	/>
	{#if isVideo && hasLoaded}
		<span class="absolute flex items-center justify-center rounded-full bg-black/55 text-white {compact ? 'size-4' : 'size-8'}">
			<IconPlay class={compact ? 'size-2.5' : 'size-4'} />
		</span>
	{/if}
{:else}
	<FileIcon category={file.category} class={iconClass} />
{/if}
