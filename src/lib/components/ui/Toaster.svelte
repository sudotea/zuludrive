<script lang="ts">
	import IconCircleAlert from '~icons/ph/warning-circle-fill';
	import IconCircleCheck from '~icons/ph/check-circle-fill';
	import IconX from '~icons/ph/x';
	import { toasts } from '$lib/stores/toasts.svelte';
	import UploadToast from '$lib/components/files/UploadToast.svelte';
</script>

<div
	class="pointer-events-none fixed inset-x-2 top-14 z-50 flex flex-col items-center gap-2 sm:top-auto sm:bottom-4"
>
	<UploadToast />
	{#each toasts.items as toast (toast.id)}
		<div
			role="status"
			class="pointer-events-auto flex w-full items-center gap-2.5 rounded-md border border-line bg-surface px-3 py-2 shadow-menu sm:w-auto sm:min-w-72"
		>
			{#if toast.kind === 'error'}
				<IconCircleAlert class="size-4 shrink-0 text-danger" />
			{:else}
				<IconCircleCheck class="size-4 shrink-0 text-success" />
			{/if}
			<span class="flex-1">{toast.message}</span>
			{#if toast.action}
				<button
					type="button"
					class="rounded-sm px-2 py-0.5 text-[13px] font-semibold text-accent hover:bg-accent-soft"
					onclick={() => toasts.runAction(toast)}
				>
					{toast.action.label}
				</button>
			{/if}
			<button
				type="button"
				class="rounded-sm p-0.5 text-ink-faint hover:bg-subtle hover:text-ink"
				aria-label="Dismiss"
				onclick={() => toasts.dismiss(toast.id)}
			>
				<IconX class="size-3.5" />
			</button>
		</div>
	{/each}
</div>
