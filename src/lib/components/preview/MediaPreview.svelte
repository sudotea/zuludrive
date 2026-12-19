<script lang="ts">
	import IconMusicNotes from '~icons/ph/music-notes';
	import type { NodeView } from '$lib/api/nodes';
	import type { PreviewSource } from '$lib/files/preview-sources';

	let { file, source }: { file: NodeView; source: PreviewSource } = $props();

	let hasCover = $state(true);

	$effect(() => {
		file.id;
		hasCover = true;
	});
</script>

{#key file.id}
	{#if file.category === 'video'}
		<!-- svelte-ignore a11y_media_has_caption -->
		<video
			src={source.contentUrl(file, true)}
			controls
			autoplay
			playsinline
			preload="metadata"
			class="max-h-[calc(100dvh-7rem)] max-w-full bg-black"
		></video>
	{:else}
		<div class="flex w-full max-w-md flex-col items-center gap-5 rounded-md bg-white/5 p-8">
			{#if hasCover}
				<img
					src={source.thumbnailUrl(file, 'large')}
					alt=""
					class="size-56 rounded-md object-cover shadow-lg"
					onerror={() => (hasCover = false)}
				/>
			{:else}
				<span class="flex size-24 items-center justify-center rounded-md bg-white/10">
					<IconMusicNotes class="size-12 text-white/70" />
				</span>
			{/if}
			<p class="max-w-full truncate text-sm text-white">{file.name}</p>
			<audio src={source.contentUrl(file, true)} controls autoplay preload="metadata" class="w-full"></audio>
		</div>
	{/if}
{/key}
