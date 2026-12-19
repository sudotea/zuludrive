<script lang="ts">
	import { onMount } from 'svelte';
	import IconCheckCircle from '~icons/ph/check-circle';
	import IconArrowCounterClockwise from '~icons/ph/arrow-counter-clockwise';
	import { errorMessage } from '$lib/api/client';
	import { addComment, fetchComments, resolveThread, type CommentThread } from '$lib/api/comments';
	import type { NodeView } from '$lib/api/nodes';
	import { onFolderChanged } from '$lib/stores/file-events';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import QuotedText from '$lib/components/editor/QuotedText.svelte';
	import CommentItem from './CommentItem.svelte';

	let { item }: { item: NodeView } = $props();

	let threads = $state<CommentThread[] | null>(null);
	let canComment = $state(false);
	let loadError = $state('');
	let newBody = $state('');
	let replyDrafts = $state<Record<string, string>>({});
	let replyingTo = $state<string | null>(null);
	let showResolved = $state(false);
	let isSending = $state(false);

	const openThreads = $derived(threads?.filter((thread) => !thread.resolved_at) ?? []);
	const resolvedThreads = $derived(threads?.filter((thread) => thread.resolved_at) ?? []);
	const shownThreads = $derived(showResolved ? [...openThreads, ...resolvedThreads] : openThreads);

	async function load() {
		try {
			const loaded = await fetchComments(item.id);
			threads = loaded.threads;
			canComment = loaded.can_comment;
			loadError = '';
		} catch (error) {
			loadError = errorMessage(error);
		}
	}

	$effect(() => {
		item.id;
		threads = null;
		load();
	});

	onMount(() => onFolderChanged(() => load()));

	async function send(body: string, threadId?: string) {
		isSending = true;
		try {
			await addComment(item.id, body, threadId);
			await load();
			return true;
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
			return false;
		} finally {
			isSending = false;
		}
	}

	async function submitNew(event: SubmitEvent) {
		event.preventDefault();
		if (await send(newBody)) newBody = '';
	}

	async function submitReply(event: SubmitEvent, threadId: string) {
		event.preventDefault();
		if (await send(replyDrafts[threadId] ?? '', threadId)) {
			replyDrafts[threadId] = '';
			replyingTo = null;
		}
	}

	async function toggleResolved(thread: CommentThread) {
		try {
			await resolveThread(thread.id, !thread.resolved_at);
			await load();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	function submitOnModifiedEnter(event: KeyboardEvent) {
		if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
			event.preventDefault();
			(event.currentTarget as HTMLTextAreaElement).form?.requestSubmit();
		}
	}
</script>

<div class="flex min-h-0 flex-col gap-3">
	{#if threads !== null && !canComment}
		<p class="rounded-md bg-subtle px-3 py-2 text-xs text-ink-muted">You can read comments. Ask the owner for commenter access to add your own.</p>
	{/if}
	<form class="space-y-1.5 {canComment ? '' : 'hidden'}" onsubmit={submitNew}>
		<textarea
			bind:value={newBody}
			rows="2"
			placeholder="Add a comment. Mention someone with @their email"
			aria-label="New comment"
			class="{INPUT_CLASS} h-auto py-1.5"
			onkeydown={submitOnModifiedEnter}
		></textarea>
		<div class="flex items-center justify-between">
			<span class="text-[11px] text-ink-faint">Ctrl+Enter to send</span>
			<Button type="submit" variant="primary" disabled={isSending || !newBody.trim()}>Comment</Button>
		</div>
	</form>

	{#if loadError}
		<FormError message={loadError} />
	{:else if threads === null}
		<Skeleton class="h-16 rounded-md" />
	{:else if threads.length === 0}
		<p class="py-3 text-center text-xs text-ink-faint">No comments yet</p>
	{:else}
		<ol class="space-y-2">
			{#each shownThreads as thread (thread.id)}
				<li class="rounded-md border border-line p-2.5 {thread.resolved_at ? 'opacity-60' : ''}">
					{#if thread.suggestion !== null}
						<div class="mb-2 space-y-1">
							<p class="text-[10px] font-semibold tracking-wide text-ink-faint uppercase">Suggested edit</p>
							{#if thread.anchor?.quote}<QuotedText text={thread.anchor.quote} tone="removed" />{/if}
							{#if thread.suggestion}<QuotedText text={thread.suggestion} tone="added" />{/if}
						</div>
					{:else if thread.anchor}
						<div class="mb-2"><QuotedText text={thread.anchor.quote} tone="comment" /></div>
					{/if}
					<div class="space-y-2.5">
						<CommentItem comment={thread.comment} onchanged={load} />
						{#each thread.replies as reply (reply.id)}
							<div class="pl-8"><CommentItem comment={reply} onchanged={load} /></div>
						{/each}
					</div>
					{#if replyingTo === thread.id}
						<form class="mt-2 space-y-1.5 pl-8" onsubmit={(event) => submitReply(event, thread.id)}>
							<textarea
								bind:value={replyDrafts[thread.id]}
								rows="2"
								placeholder="Reply"
								aria-label="Reply"
								class="{INPUT_CLASS} h-auto py-1.5"
								onkeydown={submitOnModifiedEnter}
							></textarea>
							<div class="flex justify-end gap-1.5">
								<Button onclick={() => (replyingTo = null)}>Cancel</Button>
								<Button type="submit" variant="primary" disabled={isSending || !(replyDrafts[thread.id] ?? '').trim()}>Reply</Button>
							</div>
						</form>
					{:else}
						<div class="mt-2 flex items-center gap-1 pl-8">
							{#if canComment}
								<Button variant="ghost" onclick={() => (replyingTo = thread.id)}>Reply</Button>
							{/if}
							{#if thread.can_resolve && canComment}
								<Button variant="ghost" onclick={() => toggleResolved(thread)}>
									{#if thread.resolved_at}
										<IconArrowCounterClockwise class="size-4" />
										Reopen
									{:else}
										<IconCheckCircle class="size-4" />
										Resolve
									{/if}
								</Button>
							{/if}
						</div>
					{/if}
				</li>
			{/each}
		</ol>
		{#if resolvedThreads.length > 0}
			<button type="button" class="self-start text-xs text-accent hover:underline" onclick={() => (showResolved = !showResolved)}>
				{showResolved ? 'Hide resolved' : `Show ${resolvedThreads.length} resolved`}
			</button>
		{/if}
	{/if}
</div>
