<script lang="ts">
	import { onMount } from 'svelte';
	import IconCheckCircle from '~icons/ph/check-circle';
	import IconWarning from '~icons/ph/warning';
	import { fetchMediaToolsStatus, type MediaQuality, type MediaToolsStatus } from '$lib/api/admin';
	import FormField from '$lib/components/ui/FormField.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		isEnabled: boolean;
		quality: MediaQuality;
		maxMegabytes: string;
	};

	let { isEnabled = $bindable(), quality = $bindable(), maxMegabytes = $bindable() }: Props = $props();

	const QUALITIES: { value: MediaQuality; label: string }[] = [
		{ value: 'high', label: 'High (larger files)' },
		{ value: 'balanced', label: 'Balanced (recommended)' },
		{ value: 'small', label: 'Small (more visible loss)' }
	];

	let status = $state<MediaToolsStatus | null>(null);
	let statusError = $state('');

	onMount(async () => {
		try {
			status = await fetchMediaToolsStatus();
		} catch {
			statusError = 'Could not check for ffmpeg';
		}
	});

	const ffmpeg = $derived(status?.ffmpeg ?? null);
	const isAvailable = $derived(ffmpeg !== null);
</script>

{#if !status && !statusError}
	<Skeleton class="h-10 w-full rounded-md" />
{:else if ffmpeg}
	<p class="flex items-start gap-2 rounded-md border border-line px-3 py-2 text-[12px]">
		<IconCheckCircle class="mt-0.5 size-4 shrink-0 text-success" />
		<span class="min-w-0">
			<span class="block truncate font-medium" title={ffmpeg.version}>{ffmpeg.version}</span>
			<span class="block text-ink-faint">
				{ffmpeg.has_x264 ? 'MP4 and MOV video' : 'No H.264 encoder, so video is skipped'},
				{ffmpeg.has_mp3 ? 'MP3' : 'no MP3 encoder'} and M4A audio can be compressed.
			</span>
		</span>
	</p>
{:else}
	<p class="flex items-start gap-2 rounded-md bg-subtle px-3 py-2 text-[12px] text-ink-muted">
		<IconWarning class="mt-0.5 size-4 shrink-0 text-ink-faint" />
		<span>
			{statusError || 'ffmpeg was not found on this server.'} Install it, or use the
			<code class="font-mono">zuludrive:full</code> image, and restart. Set
			<code class="font-mono">ZULUDRIVE_FFMPEG_PATH</code> if it is not on the PATH.
		</span>
	</p>
{/if}

<label class="flex items-start gap-2 {isAvailable ? '' : 'opacity-50'}">
	<input type="checkbox" bind:checked={isEnabled} disabled={!isAvailable} class="mt-0.5 accent-accent" />
	<span>
		<span class="block">Compress uploaded video and audio</span>
		<span class="block text-[11px] text-ink-faint">
			Runs in the background after the upload finishes, one file at a time. The smaller file replaces the original only when
			it saves at least 10%. WAV, FLAC and other lossless files are never changed.
		</span>
	</span>
</label>

<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
	<FormField label="Quality">
		<select bind:value={quality} disabled={!isEnabled || !isAvailable} class={INPUT_CLASS}>
			{#each QUALITIES as option (option.value)}
				<option value={option.value}>{option.label}</option>
			{/each}
		</select>
	</FormField>
	<FormField label="Largest file to compress (MB)" hint="Bigger files are kept as they are">
		<input inputmode="numeric" bind:value={maxMegabytes} disabled={!isEnabled || !isAvailable} class={INPUT_CLASS} />
	</FormField>
</div>
