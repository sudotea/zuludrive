<script lang="ts">
	import IconChat from '~icons/ph/chat-circle-text-duotone';
	import IconX from '~icons/ph/x';
	import type { CommentThread } from '$lib/api/comments';
	import type { EditorReview } from '$lib/files/editor-review.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import AnnotationComposer from './AnnotationComposer.svelte';
	import EditorThreadCard from './EditorThreadCard.svelte';

	type Props = {
		review: EditorReview;
		canComment: boolean;
		canEdit: boolean;
		isDetached: (thread: CommentThread) => boolean;
		onaccept: (thread: CommentThread) => void;
		onselect: (thread: CommentThread) => void;
	};

	let { review, canComment, canEdit, isDetached, onaccept, onselect }: Props = $props();

	const shownThreads = $derived(review.showResolved ? [...review.openThreads, ...review.resolvedThreads] : review.openThreads);

	$effect(() => {
		const activeId = review.activeThreadId;
		if (!activeId) return;
		document.getElementById(`thread-${activeId}`)?.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
	});
</script>

<aside class="flex h-full min-h-0 flex-col rounded-md border border-line bg-canvas" aria-label="Comments and suggestions">
	<header class="flex shrink-0 items-center gap-2 border-b border-line px-3 py-2">
		<h2 class="text-[13px] font-semibold">Comments</h2>
		<span class="font-mono text-[11px] text-ink-faint">{review.openThreads.length}</span>
		<div class="flex-1"></div>
		{#if review.resolvedThreads.length > 0}
			<button type="button" class="text-xs text-accent hover:underline" onclick={() => (review.showResolved = !review.showResolved)}>
				{review.showResolved ? 'Hide resolved' : `Show ${review.resolvedThreads.length} resolved`}
			</button>
		{/if}
		<button
			type="button"
			class="rounded-sm p-1 text-ink-faint hover:bg-subtle hover:text-ink"
			aria-label="Close comments"
			onclick={() => (review.isPanelOpen = false)}
		>
			<IconX class="size-4" />
		</button>
	</header>

	<div class="min-h-0 flex-1 space-y-2 overflow-y-auto p-2">
		{#if review.draft}
			<AnnotationComposer draft={review.draft} onsubmit={(input) => review.submit(input)} oncancel={() => review.cancelDraft()} />
		{/if}

		{#if review.loadError}
			<FormError message={review.loadError} />
		{:else if !review.isLoaded}
			<Skeleton class="h-20 rounded-md" />
		{:else if shownThreads.length === 0 && !review.draft}
			<div class="flex flex-col items-center gap-2 px-4 py-10 text-center">
				<IconChat class="size-8 text-ink-faint" />
				<p class="text-[13px] font-medium">No comments yet</p>
				<p class="text-xs text-ink-faint">
					{#if canComment}
						Select text and choose Comment, or switch to Suggesting and type to propose an edit.
					{:else}
						Comments and suggestions on this file show up here.
					{/if}
				</p>
			</div>
		{:else}
			<ol class="space-y-2">
				{#each shownThreads as thread (thread.id)}
					<EditorThreadCard {thread} {review} {canComment} {canEdit} isDetached={isDetached(thread)} {onaccept} {onselect} />
				{/each}
			</ol>
		{/if}
	</div>
</aside>
