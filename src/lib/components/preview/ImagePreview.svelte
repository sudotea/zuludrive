<script lang="ts">
	import IconLive from '~icons/ph/aperture';
	import type { NodeView } from '$lib/api/nodes';
	import { extractMotionVideo, findPairedVideo, mayHoldMotionVideo } from '$lib/files/live-photos';
	import type { PreviewSource } from '$lib/files/preview-sources';
	import { preview } from '$lib/stores/preview.svelte';

	let { file, source }: { file: NodeView; source: PreviewSource } = $props();

	const BROWSER_IMAGE_TYPES = ['image/jpeg', 'image/png', 'image/gif', 'image/webp', 'image/avif', 'image/svg+xml', 'image/bmp'];

	let isZoomed = $state(false);
	let hasFailed = $state(false);
	let motionVideoUrl = $state<string | null>(null);
	let isPlayingMotion = $state(false);

	const imageUrl = $derived(
		BROWSER_IMAGE_TYPES.includes(file.mime ?? '') ? source.contentUrl(file, true) : source.thumbnailUrl(file, 'large')
	);
	const pairedVideo = $derived(findPairedVideo(file, preview.files));
	const liveVideoUrl = $derived(pairedVideo ? source.contentUrl(pairedVideo, true) : motionVideoUrl);

	$effect(() => {
		file.id;
		isZoomed = false;
		hasFailed = false;
		isPlayingMotion = false;
	});

	$effect(() => {
		const photo = file;
		motionVideoUrl = null;
		if (pairedVideo || !mayHoldMotionVideo(photo)) return;

		const controller = new AbortController();
		let createdUrl: string | null = null;
		fetch(source.contentUrl(photo, true), { credentials: 'same-origin', signal: controller.signal })
			.then((response) => (response.ok ? response.arrayBuffer() : null))
			.then((bytes) => {
				const video = bytes ? extractMotionVideo(bytes) : null;
				if (video && !controller.signal.aborted) {
					createdUrl = URL.createObjectURL(video);
					motionVideoUrl = createdUrl;
				}
			})
			.catch(() => undefined);

		return () => {
			controller.abort();
			if (createdUrl) URL.revokeObjectURL(createdUrl);
		};
	});

	function playMotion() {
		if (liveVideoUrl) isPlayingMotion = true;
	}
</script>

{#if hasFailed}
	<p class="text-sm text-white/70">This image could not be shown</p>
{:else}
	<div class="relative flex size-full items-center justify-center {isZoomed ? 'overflow-auto' : 'overflow-hidden'}">
		<button
			type="button"
			class="{isZoomed ? 'cursor-zoom-out' : 'cursor-zoom-in'} m-auto block"
			aria-label={isZoomed ? 'Fit to screen' : 'Show actual size'}
			onclick={() => (isZoomed = !isZoomed)}
		>
			<img
				src={imageUrl}
				alt={file.name}
				draggable="false"
				class={isZoomed ? 'max-w-none' : 'max-h-[calc(100dvh-7rem)] max-w-full object-contain'}
				onerror={() => (hasFailed = true)}
			/>
		</button>

		{#if isPlayingMotion && liveVideoUrl}
			<video
				src={liveVideoUrl}
				autoplay
				muted
				playsinline
				class="pointer-events-none absolute inset-0 m-auto max-h-[calc(100dvh-7rem)] max-w-full object-contain"
				onended={() => (isPlayingMotion = false)}
				onerror={() => (isPlayingMotion = false)}
			></video>
		{/if}

		{#if liveVideoUrl && !isZoomed}
			<button
				type="button"
				class="absolute top-2 left-2 flex items-center gap-1 rounded-full bg-black/55 px-2 py-0.5 text-[11px] font-semibold tracking-wide text-white hover:bg-black/70"
				title="Play the moving photo"
				onclick={playMotion}
				onpointerenter={playMotion}
			>
				<IconLive class="size-3.5" />
				LIVE
			</button>
		{/if}
	</div>
{/if}
