<script lang="ts">
	import IconDownload from '~icons/ph/download-simple';
	import type { NodeView } from '$lib/api/nodes';
	import { downloadFrom, type PreviewSource } from '$lib/files/preview-sources';
	import { formatBytes } from '$lib/format';
	import FileIcon from '$lib/components/files/FileIcon.svelte';
	import Button from '$lib/components/ui/Button.svelte';

	let { file, source }: { file: NodeView; source: PreviewSource } = $props();
</script>

<div class="flex w-full max-w-xs flex-col items-center gap-3 rounded-md bg-surface p-6 text-center text-ink">
	<FileIcon category={file.category} class="size-12" />
	<div class="max-w-full">
		<p class="font-medium break-all" translate="no">{file.name}</p>
		<p class="mt-0.5 font-mono text-[11px] text-ink-faint">{formatBytes(file.size_bytes)}, {file.mime ?? 'unknown type'}</p>
	</div>
	<p class="text-xs text-ink-faint">There is no preview for this type of file</p>
	{#if source.canDownload}
		<Button variant="primary" class="w-full" onclick={() => downloadFrom(source, file)}>
			<IconDownload class="size-4" />
			Download
		</Button>
	{/if}
</div>
