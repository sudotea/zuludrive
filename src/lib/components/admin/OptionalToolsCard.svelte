<script lang="ts">
	import { onMount } from 'svelte';
	import IconCheckCircle from '~icons/ph/check-circle';
	import IconMinusCircle from '~icons/ph/minus-circle';
	import { fetchMediaToolsStatus, type MediaToolsStatus } from '$lib/api/admin';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	let status = $state<MediaToolsStatus | null>(null);
	let hasFailed = $state(false);

	onMount(async () => {
		try {
			status = await fetchMediaToolsStatus();
		} catch {
			hasFailed = true;
		}
	});

	const tools = $derived(
		status
			? [
					{
						name: 'ffmpeg',
						version: status.ffmpeg?.version ?? null,
						use: 'Video thumbnails, video and audio compression',
						variable: 'ZULUDRIVE_FFMPEG_PATH'
					},
					{
						name: 'LibreOffice',
						version: status.libreoffice,
						use: 'Thumbnails for Word, Excel and PowerPoint files',
						variable: 'ZULUDRIVE_LIBREOFFICE_PATH'
					}
				]
			: []
	);
</script>

<div class="mt-3 rounded-md border border-line bg-surface px-4 py-3.5">
	<p class="text-xs font-medium text-ink-muted">Optional tools</p>
	{#if hasFailed}
		<p class="mt-1.5 text-[13px] text-ink-faint">Could not check the tools</p>
	{:else if !status}
		<Skeleton class="mt-2 h-12 w-full rounded-md" />
	{:else}
		<ul class="mt-1.5 flex flex-col gap-2 text-[13px]">
			{#each tools as tool (tool.name)}
				<li class="flex items-start gap-2">
					{#if tool.version}
						<IconCheckCircle class="mt-0.5 size-4 shrink-0 text-success" />
					{:else}
						<IconMinusCircle class="mt-0.5 size-4 shrink-0 text-ink-faint" />
					{/if}
					<span class="min-w-0">
						<span class="block">
							<span class="font-medium">{tool.name}</span>
							<span class="ml-1 font-mono text-[11px] text-ink-faint" title={tool.version ?? undefined}>
								{tool.version ? tool.version : 'not found'}
							</span>
						</span>
						<span class="block text-[11px] text-ink-faint">
							{tool.use}.{tool.version ? '' : ` Install it or set ${tool.variable}, then restart.`}
						</span>
					</span>
				</li>
			{/each}
		</ul>
	{/if}
</div>
