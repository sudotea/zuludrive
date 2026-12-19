<script lang="ts">
	import IconArrowCounterClockwise from '~icons/ph/arrow-counter-clockwise';
	import IconCheck from '~icons/ph/check';
	import IconCheckCircle from '~icons/ph/check-circle';
	import IconX from '~icons/ph/x';
	import type { CommentThread } from '$lib/api/comments';
	import type { EditorReview } from '$lib/files/editor-review.svelte';
	import CommentItem from '$lib/components/comments/CommentItem.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import QuotedText from './QuotedText.svelte';

	type Props = {
		thread: CommentThread;
		review: EditorReview;
		isDetached: boolean;
		canComment: boolean;
		canEdit: boolean;
		onaccept: (thread: CommentThread) => void;
		onselect: (thread: CommentThread) => void;
	};

	let { thread, review, isDetached, canComment, canEdit, onaccept, onselect }: Props = $props();

	let isReplying = $state(false);
	let replyBody = $state('');
	let isSending = $state(false);

	const isActive = $derived(review.activeThreadId === thread.id);
	const isResolved = $derived(Boolean(thread.resolved_at));
	const isSuggestion = $derived(thread.suggestion !== null);
	const suggestionLabel = $derived.by(() => {
		if (!isSuggestion) return '';
		if (!thread.anchor?.quote) return 'Insert';
		return thread.suggestion ? 'Replace' : 'Delete';
	});

	async function submitReply(event: SubmitEvent) {
		event.preventDefault();
		isSending = true;
		if (await review.submit({ body: replyBody, thread_id: thread.id })) {
			replyBody = '';
			isReplying = false;
		}
		isSending = false;
	}

	function submitOnModifiedEnter(event: KeyboardEvent) {
		if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
			event.preventDefault();
			(event.currentTarget as HTMLTextAreaElement).form?.requestSubmit();
		}
	}
</script>

<li
	id="thread-{thread.id}"
	class="rounded-md border bg-surface p-2.5 transition-colors {isActive ? 'border-accent ring-2 ring-accent-soft' : 'border-line'} {isResolved
		? 'opacity-60'
		: ''}"
>
	<button type="button" class="mb-2 block w-full space-y-1 text-left" onclick={() => onselect(thread)} aria-label="Show in the text">
		{#if isSuggestion}
			<span class="block text-[10px] font-semibold tracking-wide text-ink-faint uppercase">Suggested edit: {suggestionLabel}</span>
			{#if thread.anchor?.quote}
				<QuotedText text={thread.anchor.quote} tone="removed" />
			{/if}
			{#if thread.suggestion}
				<QuotedText text={thread.suggestion} tone="added" />
			{/if}
		{:else if thread.anchor}
			<QuotedText text={thread.anchor.quote} tone="comment" />
		{/if}
		{#if isDetached && !isResolved}
			<span class="block text-[11px] text-ink-faint">The text this points to has changed</span>
		{/if}
	</button>

	<div class="space-y-2.5">
		<CommentItem comment={thread.comment} onchanged={() => review.load()} />
		{#each thread.replies as reply (reply.id)}
			<div class="pl-6"><CommentItem comment={reply} onchanged={() => review.load()} /></div>
		{/each}
	</div>

	{#if isReplying}
		<form class="mt-2 space-y-1.5" onsubmit={submitReply}>
			<textarea
				bind:value={replyBody}
				rows="2"
				placeholder="Reply"
				aria-label="Reply"
				class="{INPUT_CLASS} h-auto py-1.5"
				onkeydown={submitOnModifiedEnter}
			></textarea>
			<div class="flex justify-end gap-1.5">
				<Button onclick={() => (isReplying = false)}>Cancel</Button>
				<Button type="submit" variant="primary" disabled={isSending || !replyBody.trim()}>Reply</Button>
			</div>
		</form>
	{:else}
		<div class="mt-2 flex flex-wrap items-center gap-1">
			{#if isSuggestion && !isResolved}
				{#if canEdit}
					<Button variant="primary" disabled={isDetached} onclick={() => onaccept(thread)}>
						<IconCheck class="size-4" />
						Accept
					</Button>
				{/if}
				{#if thread.can_resolve}
					<Button onclick={() => review.setResolved(thread.id, true)}>
						<IconX class="size-4" />
						Reject
					</Button>
				{/if}
			{:else if thread.can_resolve && canComment}
				<Button variant="ghost" onclick={() => review.setResolved(thread.id, !isResolved)}>
					{#if isResolved}
						<IconArrowCounterClockwise class="size-4" />
						Reopen
					{:else}
						<IconCheckCircle class="size-4" />
						Resolve
					{/if}
				</Button>
			{/if}
			{#if canComment}
				<Button variant="ghost" onclick={() => (isReplying = true)}>Reply</Button>
			{/if}
		</div>
	{/if}
</li>
