<script lang="ts">
	import type { Snippet } from 'svelte';
	import IconX from '~icons/ph/x';

	type DialogSize = 'md' | 'lg' | 'xl';

	type Props = {
		open: boolean;
		title: string;
		onclose: () => void;
		children: Snippet;
		footer?: Snippet;
		size?: DialogSize;
	};

	const WIDTH_CLASSES: Record<DialogSize, string> = {
		md: 'sm:max-w-lg',
		lg: 'sm:max-w-2xl',
		xl: 'sm:max-w-4xl'
	};

	let { open, title, onclose, children, footer, size = 'md' }: Props = $props();

	const titleId = $props.id();

	function handleKeydown(event: KeyboardEvent) {
		if (open && event.key === 'Escape') {
			event.stopPropagation();
			onclose();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
	<div class="fixed inset-0 z-40 flex items-end justify-center p-2 sm:items-center sm:p-4">
		<button
			type="button"
			class="absolute inset-0 cursor-default bg-black/40 backdrop-blur-[1px]"
			aria-label="Close dialog"
			tabindex="-1"
			onclick={onclose}
		></button>
		<div
			role="dialog"
			aria-modal="true"
			aria-labelledby={titleId}
			class="relative flex max-h-[90vh] w-full flex-col rounded-md border border-line bg-surface shadow-menu {WIDTH_CLASSES[size]}"
		>
			<header class="flex items-center justify-between gap-3 px-5 pt-4 pb-2">
				<h2 id={titleId} class="truncate text-base font-semibold">{title}</h2>
				<button
					type="button"
					class="rounded-md p-1 text-ink-faint hover:bg-subtle hover:text-ink"
					aria-label="Close"
					onclick={onclose}
				>
					<IconX class="size-4" />
				</button>
			</header>
			<div class="min-h-0 overflow-y-auto px-5 py-2">
				{@render children()}
			</div>
			{#if footer}
				<footer class="flex items-center justify-end gap-2 px-5 pt-3 pb-4">
					{@render footer()}
				</footer>
			{:else}
				<div class="pb-3"></div>
			{/if}
		</div>
	</div>
{/if}
