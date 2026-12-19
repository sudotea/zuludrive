<script lang="ts">
	import IconImage from '~icons/ph/image-square';
	import IconTrash from '~icons/ph/trash';
	import IconUpload from '~icons/ph/upload-simple';
	import Button from '$lib/components/ui/Button.svelte';

	type Props = {
		label: string;
		hint: string;
		imageUrl: string | null;
		isBusy: boolean;
		previewClass: string;
		onupload: (file: File) => void;
		onremove: () => void;
	};

	let { label, hint, imageUrl, isBusy, previewClass, onupload, onremove }: Props = $props();

	let fileInput: HTMLInputElement | undefined = $state();

	function handleChange(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		if (file) {
			onupload(file);
		}
		input.value = '';
	}
</script>

<div class="flex items-center gap-3">
	<div class="flex size-14 shrink-0 items-center justify-center overflow-hidden rounded-md border border-line bg-canvas">
		{#if imageUrl}
			<img src={imageUrl} alt="" class="object-contain {previewClass}" />
		{:else}
			<IconImage class="size-6 text-ink-faint" />
		{/if}
	</div>
	<div class="min-w-0 flex-1">
		<p class="text-[13px] font-medium">{label}</p>
		<p class="text-[11px] text-ink-faint">{hint}</p>
	</div>
	<div class="flex shrink-0 gap-1.5">
		<Button type="button" disabled={isBusy} onclick={() => fileInput?.click()}>
			<IconUpload class="size-4" />
			{imageUrl ? 'Replace' : 'Upload'}
		</Button>
		{#if imageUrl}
			<Button type="button" variant="ghost" disabled={isBusy} onclick={onremove} aria-label="Remove {label.toLowerCase()}">
				<IconTrash class="size-4" />
			</Button>
		{/if}
	</div>
	<input
		bind:this={fileInput}
		type="file"
		accept="image/png,image/jpeg,image/gif,image/webp"
		class="hidden"
		onchange={handleChange}
	/>
</div>
