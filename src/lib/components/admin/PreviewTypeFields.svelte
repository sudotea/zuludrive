<script lang="ts">
	import type { PreviewTypes } from '$lib/api/admin';

	let { types = $bindable(), disabled = false }: { types: PreviewTypes; disabled?: boolean } = $props();

	const OPTIONS: { key: keyof PreviewTypes; label: string; hint: string }[] = [
		{ key: 'photos', label: 'Photos and images', hint: 'JPEG, PNG, GIF, WebP, BMP, TIFF' },
		{ key: 'heif', label: 'HEIC and AVIF photos', hint: 'Photos from phones' },
		{ key: 'raw', label: 'RAW camera photos', hint: 'CR2, CR3, NEF, ARW, DNG, RAF and more' },
		{ key: 'pdf', label: 'PDF', hint: 'First page' },
		{ key: 'video', label: 'Video', hint: 'A frame from the video, needs ffmpeg' },
		{ key: 'audio_covers', label: 'Audio cover art', hint: 'Album art inside music files' },
		{ key: 'office', label: 'Office files', hint: 'Word, Excel and PowerPoint, needs LibreOffice' }
	];
</script>

<fieldset class="grid grid-cols-1 gap-2 sm:grid-cols-2" {disabled}>
	<legend class="mb-1.5 text-xs font-medium text-ink-muted">Make thumbnails for</legend>
	{#each OPTIONS as option (option.key)}
		<label class="flex items-start gap-2 {disabled ? 'opacity-50' : ''}">
			<input type="checkbox" bind:checked={types[option.key]} class="mt-0.5 accent-accent" />
			<span>
				<span class="block">{option.label}</span>
				<span class="block text-[11px] text-ink-faint">{option.hint}</span>
			</span>
		</label>
	{/each}
</fieldset>
