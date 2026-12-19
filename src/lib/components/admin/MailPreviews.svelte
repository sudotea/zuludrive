<script lang="ts">
	import { onMount } from 'svelte';
	import { errorMessage } from '$lib/api/client';
	import { fetchMailPreviews, type MailPreview } from '$lib/api/admin';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	type Format = 'html' | 'text';

	let previews = $state<MailPreview[]>([]);
	let activeKind = $state('');
	let format = $state<Format>('html');
	let loadError = $state('');

	onMount(async () => {
		try {
			previews = await fetchMailPreviews();
			activeKind = previews[0]?.kind ?? '';
		} catch (error) {
			loadError = errorMessage(error);
		}
	});

	const active = $derived(previews.find((preview) => preview.kind === activeKind));

	function segmentClass(isActive: boolean): string {
		return `rounded-sm px-2.5 py-1 text-[12px] ${isActive ? 'bg-surface font-medium text-ink shadow-[0_1px_2px_rgb(0_0_0/0.08)]' : 'text-ink-muted hover:text-ink'}`;
	}
</script>

<section class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5" aria-label="Email designs">
	<div>
		<h2 class="text-[13px] font-semibold">Email designs</h2>
		<p class="mt-0.5 text-xs text-ink-faint">
			Every email the server sends, with sample details. They use the site name and brand color from Settings.
		</p>
	</div>

	{#if loadError}
		<FormError message={loadError} />
	{:else if !active}
		<Skeleton class="h-96 rounded-md" />
	{:else}
		<div class="flex flex-wrap items-center justify-between gap-2">
			<div class="flex flex-wrap gap-1" role="tablist" aria-label="Email">
				{#each previews as preview (preview.kind)}
					<button
						type="button"
						role="tab"
						aria-selected={preview.kind === activeKind}
						class="rounded-md px-2.5 py-1 text-[12px] {preview.kind === activeKind
							? 'bg-accent-soft font-medium text-accent'
							: 'text-ink-muted hover:bg-subtle hover:text-ink'}"
						onclick={() => (activeKind = preview.kind)}
					>
						{preview.label}
					</button>
				{/each}
			</div>
			<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Format">
				<button type="button" role="radio" aria-checked={format === 'html'} class={segmentClass(format === 'html')} onclick={() => (format = 'html')}>
					HTML
				</button>
				<button type="button" role="radio" aria-checked={format === 'text'} class={segmentClass(format === 'text')} onclick={() => (format = 'text')}>
					Plain text
				</button>
			</div>
		</div>

		<div class="overflow-hidden rounded-md border border-line">
			<p class="truncate bg-subtle/70 px-3 py-2 text-xs">
				<span class="text-ink-faint">Subject:</span>
				<span class="font-medium">{active.mail.subject}</span>
			</p>
			{#if format === 'html'}
				<iframe title="{active.label} email preview" sandbox="" srcdoc={active.mail.html} class="block h-[32rem] w-full bg-white"></iframe>
			{:else}
				<pre class="max-h-[32rem] overflow-auto bg-field p-4 font-mono text-[12px] leading-5 whitespace-pre-wrap">{active.mail.text}</pre>
			{/if}
		</div>
	{/if}
</section>
