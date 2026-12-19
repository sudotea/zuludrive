<script lang="ts">
	import IconInfo from '~icons/ph/info';
	import IconWarning from '~icons/ph/warning';
	import IconClose from '~icons/ph/x';
	import { renderShortMarkdown } from '$lib/markdown/inline';
	import { site } from '$lib/stores/site.svelte';

	const DISMISSED_STORAGE_KEY = 'zuludrive-dismissed-announcement';

	let dismissedMessage = $state(localStorage.getItem(DISMISSED_STORAGE_KEY) ?? '');
	let html = $state('');

	const message = $derived(site.announcementMessage);
	const isWarning = $derived(site.announcementLevel === 'warning');
	const isVisible = $derived(message !== '' && message !== dismissedMessage && html !== '');

	$effect(() => {
		const source = message;
		if (!source) {
			html = '';
			return;
		}
		renderShortMarkdown(source).then((rendered) => {
			if (source === message) html = rendered;
		});
	});

	function dismiss() {
		dismissedMessage = message;
		localStorage.setItem(DISMISSED_STORAGE_KEY, message);
	}
</script>

{#if isVisible}
	<div
		role="status"
		class="mx-2 mt-2 flex items-start gap-2.5 rounded-md border px-3 py-2 text-[13px] md:mr-2 md:ml-0 {isWarning
			? 'border-amber-300 bg-amber-50 text-amber-900 dark:border-amber-500/40 dark:bg-amber-500/10 dark:text-amber-200'
			: 'border-line bg-accent-soft text-ink'}"
	>
		{#if isWarning}
			<IconWarning class="mt-0.5 size-4 shrink-0" />
		{:else}
			<IconInfo class="mt-0.5 size-4 shrink-0 text-accent" />
		{/if}
		<div class="announcement-text min-w-0 flex-1">{@html html}</div>
		<button
			type="button"
			class="rounded p-0.5 opacity-70 hover:opacity-100"
			aria-label="Dismiss announcement"
			title="Dismiss"
			onclick={dismiss}
		>
			<IconClose class="size-3.5" />
		</button>
	</div>
{/if}

<style>
	.announcement-text :global(p) {
		margin: 0;
	}
	.announcement-text :global(p + p) {
		margin-top: 0.25rem;
	}
	.announcement-text :global(a) {
		text-decoration: underline;
	}
	.announcement-text :global(ul),
	.announcement-text :global(ol) {
		margin: 0.25rem 0 0 1.1rem;
		list-style: revert;
	}
	.announcement-text :global(code) {
		font-size: 0.92em;
	}
</style>
